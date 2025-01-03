use std::cell::Cell;

use avian2d::prelude::{Collider, CollisionEnded, CollisionStarted};
use bevy::prelude::*;

use crate::{bundles::{ItemBundle, PhysicsBundle, SensorBundle}, inventory::container::AddEntityToEnvInvEvent, models::entity::{Item, ItemSlot, Rotate, Slot}, player::Player};

use super::container::{AddEntityToInvEvent, EnvironmentContainerMarker, InventoryAddEvent, InventoryContainer, LinkedItem, CELL_SIZE};

#[derive(Resource)]
pub struct Interaction {
    //entity: Entity,
    pub active_entity: Option<Entity>,
    pub active_cell: Option<Entity>,
    pub old_rotate: Option<Rotate>,
    pub offset: Vec2,
    canvas: Entity,
}

impl Interaction {
    pub fn new(canvas: Entity) -> Self {
        Interaction {
            active_entity: None,
            active_cell: None,
            old_rotate: None,
            offset: Vec2::new(0., 0.),
            canvas,
        }
    }
    pub fn is_active(interaction: Res<Interaction>) -> bool {
        interaction.active_entity.is_some()
    }

    pub fn get_canvas(&self) -> Entity {
        self.canvas
    }
}

pub fn grab_entity(
    windows: Query<&Window>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut interaction: ResMut<Interaction>,
    mut query: Query<
        (
            Entity,
            &Item,
            &mut Node,
            &mut GlobalTransform,
            &Parent,
        ),
        (
            With<Item>,
            With<crate::models::entity::ItemSlot>,
        ),
    >,
    mut commands: Commands,
    mut slot_query: Query<&mut Slot>,
    mut inv_query: Query<&mut InventoryContainer>,
) {
    let window = windows.single();
    if buttons.pressed(MouseButton::Left) && interaction.active_entity.is_none() {
        for (entity,item, style, transform,parent) in query.iter_mut() {
            let size: (f32, f32) = match (style.width, style.height) {
                (Val::Px(width), Val::Px(height)) => (width, height),
                _ => unreachable!(),
            };
            let x_min = transform.affine().translation.x - size.0 / 2.;
            let y_min = transform.affine().translation.y - size.1 / 2.;
            let x_max = transform.affine().translation.x + size.0 / 2.;
            let y_max = transform.affine().translation.y + size.1 / 2.;
            let cursor_pos = window.cursor_position().unwrap();
            info!(
                "{} {} {} {} {} {}",
                x_min, x_max, y_min, y_max, cursor_pos.x, cursor_pos.y
            );
            if cursor_pos.x >= x_min
                && cursor_pos.x <= x_max
                && cursor_pos.y >= y_min
                && cursor_pos.y <= y_max
            {
                interaction.active_entity = Some(entity);
                interaction.active_cell = Some(parent.get());     
                interaction.old_rotate = Some(item.icon_info.rotation);           
                commands.entity(interaction.canvas).add_child(entity);
                interaction.offset = Vec2::new(cursor_pos.x - x_min, cursor_pos.y - y_min);

                let parent_slot = slot_query.get_mut(interaction.active_cell.unwrap()).unwrap();
                let parent_x = parent_slot.x;
                let parent_y = parent_slot.y;
            
                let inv = inv_query.get_mut(parent_slot.inventory).unwrap();
                for x in 0..item.icon_info.rotation_size().0 {
                    for y in 0..item.icon_info.rotation_size().1 {
                        let mut slot = slot_query.get_mut(inv.items[(parent_y + y) as usize][(parent_x + x) as usize]).unwrap();
                        slot.is_free = true;
                        slot.item = None;
                    }
                }
            }
        }
    }
    if interaction.active_entity.is_some() {
        if let Some(cursor) = window.cursor_position() {
            let (x, y) = (cursor.x, cursor.y);
            let mut style = query.get_mut(interaction.active_entity.unwrap()).unwrap().2;
            style.top = Val::Px(y - interaction.offset.y);
            style.left = Val::Px(x - interaction.offset.x);
        }
    }
}

fn place_entity(
    commands: &mut Commands,
    cells_query: &mut Query<&mut Slot>,
    entity: Entity,
    parent_cell: Entity,
    inv: &mut InventoryContainer,
    icon_size: (i32, i32),
) -> bool {
    let cell1 = cells_query.get_mut(parent_cell).unwrap();
    let (offset_x, offset_y) = (cell1.x, cell1.y);

    // Quick bounds check
    if offset_y + icon_size.1 > inv.items.len() as i32 
        || offset_x + icon_size.0 > inv.items[0].len() as i32 {
        return false
    }
    
    let mut all_free = true;
    for x in 0..icon_size.0 {
        for y in 0..icon_size.1 {
            let cell = cells_query.get_mut(inv.items[(offset_y + y) as usize][(offset_x + x) as usize]).unwrap();
            if !cell.is_free {
                all_free = false;
            }
        }
    }
    if !all_free {
        return false
    }

    // Mark cells as not free
    let mut cell1 = cells_query.get_mut(parent_cell).unwrap();
    commands.entity(parent_cell).add_child(entity);
    cell1.is_free = false;
    cell1.item = Some(entity);
    for x in 0..icon_size.0 {
        for y in 0..icon_size.1 {
            let mut cell = cells_query.get_mut(inv.items[(offset_y + y) as usize][(offset_x + x) as usize]).unwrap();
            cell.is_free = false;
            cell.item = Some(entity);
        }
    }
    true
}

pub(super) fn place_entity_to_inventory(
    mut commands: Commands,
    mut cells_query: Query<&mut Slot>,
    mut drop_event: EventReader<DropEntityToCellEvent>,
    mut entity_query: Query<(&mut Item, &mut Node, &ImageNode), (With<ItemSlot>)>,
    mut entity_query_with_marker: Query<(&mut LinkedItem)>,
    mut inv: Query<&mut InventoryContainer>,
    mut interaction: ResMut<Interaction>,
    environment_inv: Query<Entity, With<EnvironmentContainerMarker>>,
    player_query: Query<&Transform, With<Player>>,
    mut remove_from_inv_event: EventWriter<RemoveEntityFromInvEvent>,
) {
    for event in drop_event.read() {
        let (entity, mut node, image) = entity_query.get_mut(event.entity).unwrap();
        let cell_inventory = {
            let cell = cells_query.get_mut(event.parent_cell).unwrap();
            cell.inventory
        };
        let mut inv = inv.get_mut(cell_inventory).unwrap();
        let icon_size = entity.icon_info.rotation_size();
        // set cells in not free state
        if entity.icon_info.rotation == Rotate::Up 
        || entity.icon_info.rotation == Rotate::Down {
            if entity.icon_info.x > entity.icon_info.y {
                node.left = Val::Px(-(entity.icon_info.x as f32 - entity.icon_info.y as f32) * CELL_SIZE / 2.);
                node.top = Val::Px(-(entity.icon_info.y as f32 - entity.icon_info.x as f32) * CELL_SIZE / 2.);
            }
            else {
                node.left = Val::Px((entity.icon_info.x as f32 - entity.icon_info.y as f32) * CELL_SIZE / 2.);
                node.top = Val::Px(-(entity.icon_info.y as f32 - entity.icon_info.x as f32) * CELL_SIZE / 2.);
            }

        }
        else {
            node.left = Val::Px(0.0);
            node.top = Val::Px(0.0);
        }
        
        let success = place_entity(
            &mut commands,
            &mut cells_query,
            event.entity,
            event.parent_cell,
            &mut inv,
            icon_size,
        );
        if success {
            if cell_inventory != environment_inv.get_single().unwrap() {
                if let Ok(marker) = entity_query_with_marker.get_mut(event.entity) {
                    commands.entity(marker.parent).despawn_recursive();
                    commands.entity(event.entity).remove::<LinkedItem>();
                }
            }
            else {
                let sprite_id = commands.spawn(ItemBundle{
                    physics_bundle: PhysicsBundle{
                        sprite: Sprite{
                            image: image.image.clone(),
                            texture_atlas: Some(TextureAtlas{
                                layout: image.texture_atlas.as_ref().unwrap().layout.clone(),
                                index: 0,
                            }),
                            custom_size: Some(Vec2::new(50.0, 50.0)),
                            ..default()
                        },
                        collider: Collider::capsule(25.0, 0.0),
                        transform: *player_query.single(),
                        ..default()
                    },
                    item: *entity
                },).with_children(|parent| {
                    parent.spawn(SensorBundle::default());
                }).id();
                let entity_to_remove = event.entity;
                remove_from_inv_event.send(RemoveEntityFromInvEvent {
                    check: Box::new(move |id| id == entity_to_remove),
                    inventory: cell_inventory,
                });

            }
        }
        else    {
            place_entity(
                &mut commands,
                &mut cells_query,
                event.entity,
                interaction.active_cell.unwrap(),
                &mut inv,
                icon_size,
            );
        }
        interaction.active_entity = None;
        interaction.active_cell = None;
    }
}

pub fn add_to_inventory<T: InventoryAddEvent>(
    mut add_to_inv_event: EventReader<T>,
    mut inv_query: Query<&mut InventoryContainer>,
    mut cell_query: Query<&mut Slot>,
    mut commands: Commands,
) {
    for event in add_to_inv_event.read() {
        info!("Adding entity to inventory");
        let mut inv = inv_query.get_mut(event.get_inventory()).unwrap();
        let (icon_x, icon_y) = event.get_item().icon_info.rotation_size();
        
        'outer: for y in 0..(inv.items.len() as i32 - icon_y + 1) {
            for x in 0..(inv.items[0].len() as i32 - icon_x + 1) {
                let mut can_place = true;
                let mut cells_to_occupy = Vec::new();
                
                // Check if all required cells are free
                'check: for dy in 0..icon_y {
                    for dx in 0..icon_x {
                        let cell_entity = inv.items[y as usize + dy as usize][x as usize + dx as usize];
                        let cell = cell_query.get_mut(cell_entity).unwrap();
                        
                        if !cell.is_free {
                            info!("Cell {} {} is not free", x + dx, y + dy);
                            can_place = false;
                            break 'check;
                        }
                        cells_to_occupy.push(cell_entity);
                    }
                }
                
                if can_place {
                    info!("Placing entity at {} {}", x, y);
                    let start_cell = inv.items[y as usize][x as usize];
                    let icon_info = event.get_item().icon_info;
                    let id = commands.spawn(event.create_bundle()).id();
                    place_entity(
                        &mut commands,
                        &mut cell_query,
                        id,
                        start_cell,
                        &mut inv,
                        (icon_x, icon_y),
                    );
                    break 'outer;
                }
            }
        }
    }
}

pub fn remove_from_inventory(
    mut remove_from_inv_event: EventReader<RemoveEntityFromInvEvent>,
    mut inv_query: Query<&mut InventoryContainer>,
    mut cell_query: Query<&mut Slot>,
    mut item_query: Query<&Item, With<ItemSlot>>,
    mut commands: Commands
) {
    for event in remove_from_inv_event.read() {
        let mut item_id = None;
        let mut inv = inv_query.get_mut(event.inventory).unwrap();
        for x in inv.items.iter_mut() {
            for y in x.iter_mut() {
                let mut slot = cell_query.get_mut(*y).unwrap();
                if let Some(id) = slot.item {
                    let item = item_query.get(id).unwrap();
                    if (event.check)(id) {
                        item_id = Some(id);
                        slot.is_free = true;
                        slot.item = None;
                    }
                }
            }
        }

        if let Some(id) = item_id {
            commands.entity(id).despawn();
        }
    }
    
}
#[derive(Event)]
pub struct RemoveEntityFromInvEvent {
    check:  Box<dyn Fn(Entity) -> bool + Send + Sync>,
    inventory: Entity,
}

pub fn drop_entity(
    mut query: Query<
        (
            &mut BackgroundColor,
            &mut GlobalTransform,
            &mut crate::models::entity::Item,
        ),
        Without<Slot>,
    >,
    mut cells_query: Query<(&mut Slot, &mut GlobalTransform)>,
    mut interaction: ResMut<Interaction>,
    mut inv_query: Query<&mut InventoryContainer>,
    mut drop_entity: EventWriter<DropEntityToCellEvent>
) {
    let (mut color, transform, mut entity) =
        query.get_mut(interaction.active_entity.unwrap()).unwrap();
    color.0 = Color::linear_rgba(0.0, 0.0, 0.0, 0.);
    // find cell where entity will be dropped
    for (cell1, cell_transform) in cells_query.iter_mut() {
        let x_min = cell_transform.affine().translation.x - CELL_SIZE / 2.;
        let y_min = cell_transform.affine().translation.y - CELL_SIZE / 2.;
        let x_max = cell_transform.affine().translation.x + CELL_SIZE / 2.;
        let y_max = cell_transform.affine().translation.y + CELL_SIZE / 2.;
        let (ico_x, ico_y) = entity.icon_info.rotation_size();
        if transform.affine().translation.x - ((ico_x as f32 - 1.) / 2.) * CELL_SIZE
            >= x_min
            && transform.affine().translation.x
                - ((ico_x as f32 - 1.) / 2.) * CELL_SIZE
                <= x_max
            && transform.affine().translation.y
                - ((ico_y as f32 - 1.) / 2.) * CELL_SIZE
                >= y_min
            && transform.affine().translation.y
                - ((ico_y as f32 - 1.) / 2.) * CELL_SIZE
                <= y_max
        {
            let inv = inv_query
                .get_mut(cell1.inventory)
                .expect("Container not found");
            drop_entity.send(DropEntityToCellEvent {
                parent_cell: cell1.id,
                entity: interaction.active_entity.unwrap(),
            });
            return;
        }
    }
    drop_entity.send(DropEntityToCellEvent {
        parent_cell: interaction.active_cell.unwrap(),
        entity: interaction.active_entity.unwrap(),
    });
}

pub(super) fn rotate(
    mut query: Query<
        (
            &mut Transform,
            &mut crate::models::entity::Item,
        ),  
    >,
    interaction: ResMut<Interaction>,
) {
    let (mut transform, mut entity) = query.get_mut(interaction.active_entity.unwrap()).unwrap();
    entity.icon_info.rotate();
    transform.rotation = Quat::from_rotation_z(entity.icon_info.rotation_angle());
}

fn abort_interaction(mut interaction: ResMut<Interaction>) {
    interaction.active_entity = None;
}
fn swap_entity(mut interaction: ResMut<Interaction>) {
    interaction.active_entity = None;
}
// TODO: This is a temporary solution
pub fn pickup_item(
    mut collision_started: EventReader<CollisionStarted>,
    mut collision_ended: EventReader<CollisionEnded>,
    mut environment_inv: Query<(Entity),With<EnvironmentContainerMarker>>,
    mut item_query: Query<(&mut Item, &mut Sprite), Without<ItemSlot>>,
    mut player_query: Query<(&mut Player)>,
    parent_query: Query<&Parent>,
    mut add_to_inv_event: EventWriter<AddEntityToEnvInvEvent>,
    mut remove_from_inv_event: EventWriter<RemoveEntityFromInvEvent>,
    mut item_with_marker: Query<(Entity, &LinkedItem)>,
) {
    fn handle_collision_start(
        entity: Entity,
        player: Entity,
        parent_query: &Query<&Parent>,
        item_query: &mut Query<(&mut Item, &mut Sprite), Without<ItemSlot>>,
        player_query: &mut Query<&mut Player>,
        environment_inv: Entity,
        add_to_inv_event: &mut EventWriter<AddEntityToEnvInvEvent>,
    ) {
        if let Ok(parent) = parent_query.get(entity) {
            if let Ok((mut item, mut sprite)) = item_query.get_mut(parent.get()) {
                if player_query.get_mut(player).is_ok() {
                    add_to_inv_event.send(AddEntityToEnvInvEvent {
                        item: *item,
                        inventory: environment_inv,
                        parent_item: parent.get(),
                        texture: sprite.image.clone(),
                        texture_atlas: sprite.texture_atlas.clone(),
                    });
                    info!("Item picked up: {}", item.name);
                }
            }
        }
    }

    fn handle_collision_end(
        entity: Entity,
        player: Entity,
        parent_query: &Query<&Parent>,
        item_query: &mut Query<(&mut Item, &mut Sprite), Without<ItemSlot>>,
        item_with_marker: &mut Query<(Entity, &LinkedItem)>,
        player_query: &mut Query<&mut Player>,
        environment_inv: Entity,
        remove_from_inv_event: &mut EventWriter<RemoveEntityFromInvEvent>,
    ) {
        if let Ok(parent) = parent_query.get(entity) {
            if let Ok((mut item, _)) = item_query.get_mut(parent.get()) {
                if player_query.get_mut(player).is_ok() {
                    for (check_parent, marker) in item_with_marker.iter() {
                        if marker.parent == parent.get() {
                            remove_from_inv_event.send(RemoveEntityFromInvEvent {
                                check: Box::new(move |id| id == check_parent),
                                inventory: environment_inv,
                            });
                        }
                    }
                    info!("Item dropped: {}", item.name);
                }
            }
        }
    }

    for event in collision_started.read() {
        let env_inv = environment_inv.single();
        
        // Try both event.0 -> event.1 and event.1 -> event.0 directions
        handle_collision_start(
            event.0,
            event.1,
            &parent_query,
            &mut item_query,
            &mut player_query,
            env_inv,
            &mut add_to_inv_event,
        );
        
        handle_collision_start(
            event.1,
            event.0,
            &parent_query,
            &mut item_query,
            &mut player_query,
            env_inv,
            &mut add_to_inv_event,
        );
    }
    for event in collision_ended.read() {
        let env_inv = environment_inv.single();
        
        // Try both event.0 -> event.1 and event.1 -> event.0 directions
        handle_collision_end(
            event.0,
            event.1,
            &parent_query,
            &mut item_query,
            &mut item_with_marker,
            &mut player_query,
            env_inv,
            &mut remove_from_inv_event,
        );
        
        handle_collision_end(
            event.1,
            event.0,
            &parent_query,
            &mut item_query,
            &mut item_with_marker,
            &mut player_query,
            env_inv,
            &mut remove_from_inv_event,
        );
    }

}

#[derive(Event)]
pub struct DropEntityToCellEvent {
    parent_cell: Entity,
    entity: Entity,
}
