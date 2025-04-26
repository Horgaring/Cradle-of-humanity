
use avian2d::prelude::{CollisionEnded, CollisionStarted};
use bevy::{prelude::*, render::primitives::Aabb};
use coh_config::KeyBoardConfig;
use coh_item::{ bundles::{ItemBundle, SensorBundle}, models::entity::*};
use coh_player::Player;
use crate::common::{bundles::ItemSlotBundle, resources::InventoryState, slot::{ItemSlot, Slot}};
use super::{container::{EnvironmentContainerMarker, InventoryContainer, ItemLink, CELL_SIZE}, common::events::*};

#[allow(clippy::too_many_arguments)]
#[allow(clippy::type_complexity)]
pub fn grab_entity(
    windows: Query<&Window>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut interaction: ResMut<InventoryState>,
    mut query: Query<
        (
            Entity,
            &Item,
            &ComputedNode,
            &mut GlobalTransform,
            &Parent,
        ),
        (
            With<Item>,
            With<ItemSlot>,
        ),
    >,
    mut commands: Commands,
    mut slot_query: Query<&mut Slot>,
    mut inv_query: Query<&mut InventoryContainer>,
) {
    let window = windows.single();
    if buttons.pressed(MouseButton::Left) && interaction.active_entity.is_none() {
        for (entity,item, comp_node, transform,parent) in query.iter_mut() {
            let (x_min, x_max, y_min, y_max) = get_entity_bounds(&transform, comp_node.size());
            let cursor_position = window.cursor_position().unwrap();
            if cursor_position.x >= x_min
                && cursor_position.x <= x_max
                && cursor_position.y >= y_min
                && cursor_position.y <= y_max
            {
                interaction.active_entity = Some(entity);
                interaction.old_slot = Some(parent.get());     
                interaction.old_rotate = Some(item.icon_info.rotation);           
                commands.entity(interaction.get_canvas()).add_child(entity);
                interaction.offset = Vec2::new(cursor_position.x - x_min, cursor_position.y - y_min);

                let parent_slot = slot_query.get_mut(interaction.old_slot.unwrap()).unwrap();
                let parent_x = parent_slot.x;
                let parent_y = parent_slot.y;
            
                let inv = inv_query.get_mut(parent_slot.inventory).unwrap();
                for x in 0..item.icon_info.bounding_box_size().0 {
                    for y in 0..item.icon_info.bounding_box_size().1 {
                        let mut slot = slot_query.get_mut(inv.items[(parent_y + y) as usize][(parent_x + x) as usize]).unwrap();
                        slot.is_free = true;
                        slot.item = None;
                    }
                }
            }
        }
    }
}

pub(crate) fn move_entity(
    mut interaction: ResMut<InventoryState>,
    windows: Query<&Window>,
    mut query: Query<&mut Node,(With<Item>,With<ItemSlot>)>,
){
    if interaction.active_entity.is_some() {
        if let Some(cursor_position) = windows.single().cursor_position() {
            let (x, y) = (cursor_position.x, cursor_position.y);
            let Ok(mut node) = query.get_mut(interaction.active_entity.unwrap()) else {
                interaction.active_entity = None;
                interaction.old_slot = None;
                return
            };
            node.top = Val::Px(y - interaction.offset.y);
            node.left = Val::Px(x - interaction.offset.x);
        }
    }
}

fn get_entity_bounds(transform: &GlobalTransform, size: Vec2) -> (f32, f32, f32, f32) {
    let x_min = transform.affine().translation.x - size.x / 2.;
    let y_min = transform.affine().translation.y - size.y / 2.;
    let x_max = transform.affine().translation.x + size.x / 2.;
    let y_max = transform.affine().translation.y + size.y / 2.;

    (x_min, x_max, y_min, y_max)
}

fn place_entity(
    commands: &mut Commands,
    cells_query: &mut Query<&mut Slot>,
    entity: Entity,
    parent_cell: Entity,
    inv: &mut InventoryContainer,
    icon_size: (i32, i32),
) -> bool {
    let initial_cell = cells_query.get_mut(parent_cell).unwrap();
    let (offset_x, offset_y) = (initial_cell.x, initial_cell.y);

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
    let mut initial_cell = cells_query.get_mut(parent_cell).unwrap();
    commands.entity(parent_cell).add_child(entity);
    initial_cell.is_free = false;
    initial_cell.item = Some(entity);
    for x in 0..icon_size.0 {
        for y in 0..icon_size.1 {
            let mut cell = cells_query.get_mut(inv.items[(offset_y + y) as usize][(offset_x + x) as usize]).unwrap();
            cell.is_free = false;
            cell.item = Some(entity);
        }
    }
    true
}

#[allow(clippy::too_many_arguments)]
pub(super) fn place_entity_to_inventory(
    mut commands: Commands,
    mut cell_query: Query<&mut Slot>,
    mut event: EventReader<PlaceItemToCellEvent>,
    mut entity_query: Query<(&mut Item, &mut Node, &ImageNode), With<ItemSlot>>,
    mut entity_query_with_marker: Query<&mut ItemLink>,
    mut inv_query: Query<&mut InventoryContainer>,
    mut interaction: ResMut<InventoryState>,
    environment_inv: Query<Entity, With<EnvironmentContainerMarker>>,
    player_query: Query<&Transform, With<Player>>,
    q_children: Query<&Children>,
) {
    for event in event.read() {
        let (item, mut node, image) = entity_query.get_mut(event.entity).unwrap();
        let inv_id = cell_query.get_mut(event.parent_cell).unwrap().inventory;
        let mut inv = inv_query.get_mut(inv_id).unwrap();
        let icon_size = item.icon_info.bounding_box_size();
        adjust_entity_position(&mut node, &item);
        
        let Ok(player_transform) = player_query.get_single() else {
            continue;
        };

        let entity = match entity_query_with_marker.get_mut(event.entity) {
            Ok(marker) if inv_id != environment_inv.get_single().unwrap() => marker.parent,
            _ => event.entity,
        };
        
        let success = place_entity(
            &mut commands,
            &mut cell_query,
            entity,
            event.parent_cell,
            &mut inv,
            icon_size,
        );
        if success {
            if inv_id != environment_inv.get_single().unwrap() {
                if let Ok(marker) = entity_query_with_marker.get_mut(event.entity) {
                    commands.entity(event.entity).despawn();
                    commands.entity(marker.parent)
                        .remove::<ItemBundle>()
                        .remove::<Aabb>()
                        .insert(ItemSlotBundle::new(item.icon_info.x, item.icon_info.y, image.image.clone(), image.texture_atlas.clone(), CELL_SIZE));
                    for child in q_children.get(marker.parent).unwrap().iter() {
                        commands.entity(*child).despawn_recursive();
                    }
                }
                
            }
            else if let Err(_marker) = entity_query_with_marker.get_mut(event.entity) {
                let sensor_id = commands.spawn(SensorBundle::default()).id();
                commands.entity(event.entity)
                    .remove::<ComputedNode>()
                    .remove::<ItemSlotBundle>()
                    .insert(ItemBundle::default())
                    .insert(Transform::from_translation(player_transform.translation))
                    .insert(Sprite{
                        image: image.image.clone(),
                        texture_atlas: image.texture_atlas.clone(),
                        ..default()
                    })
                    .add_child(sensor_id)
                    .remove_parent();
                let remove_entity = event.entity;
                update_slots_availability(inv_id,&mut inv_query,&mut cell_query, remove_entity, true);
            }
        }
        else    {
            place_entity(
                &mut commands,
                &mut cell_query,
                event.entity,
                interaction.old_slot.unwrap(),
                &mut inv,
                icon_size,
            );
        }
        interaction.active_entity = None;
        interaction.old_slot = None;
    }
}

fn adjust_entity_position(node: &mut Node, entity: &Item) {
    if entity.icon_info.rotation == Rotate::Up || entity.icon_info.rotation == Rotate::Down {
        if entity.icon_info.x > entity.icon_info.y {
            node.left = Val::Px(-(entity.icon_info.x as f32 - entity.icon_info.y as f32) * CELL_SIZE / 2.);
            node.top = Val::Px(-(entity.icon_info.y as f32 - entity.icon_info.x as f32) * CELL_SIZE / 2.);
        } else {
            node.left = Val::Px((entity.icon_info.x as f32 - entity.icon_info.y as f32) * CELL_SIZE / 2.);
            node.top = Val::Px(-(entity.icon_info.y as f32 - entity.icon_info.x as f32) * CELL_SIZE / 2.);
        }
    } else {
        node.left = Val::Px(0.0);
        node.top = Val::Px(0.0);
    }
}

pub fn add_to_inventory<T: InventoryAddEvent>(
    mut add_to_inv_event: EventReader<T>,
    mut inv_query: Query<&mut InventoryContainer>,
    mut cell_query: Query<&mut Slot>,
    mut commands: Commands,
) {
    for event in add_to_inv_event.read() {
        let mut inv = inv_query.get_mut(event.get_inventory()).unwrap();
        let (icon_x, icon_y) = event.get_item().icon_info.bounding_box_size();
        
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
                            can_place = false;
                            break 'check;
                        }
                        cells_to_occupy.push(cell_entity);
                    }
                }
                
                if can_place {
                    info!("Placing entity at {} {}", x, y);
                    let start_cell = inv.items[y as usize][x as usize];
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
    mut commands: Commands
) {
    for event in remove_from_inv_event.read() {
        update_slots_availability(event.inventory, &mut inv_query, &mut cell_query, event.entity_id, true);
        commands.entity(event.entity_id).despawn_recursive();
    }
    
}

pub(crate) fn update_slots_availability(
    inv_id: Entity,
    inv_query: &mut Query<&mut InventoryContainer>,
    cell_query: &mut Query<&mut Slot>,
    entity_id: Entity,
    is_free: bool,
){
    let mut inv = inv_query.get_mut(inv_id).unwrap();
    for x in inv.items.iter_mut() {
        for y in x.iter_mut() {
            let mut slot = cell_query.get_mut(*y).unwrap();
            if let Some(id) = slot.item {
                if id == entity_id {
                    if is_free {
                        slot.item = None;
                        slot.is_free = true;
                    } else {
                        slot.item = Some(entity_id);
                        slot.is_free = false;
                    }
                }
            }
        }
   }
}

pub fn drop_entity(
    mut query: Query<
        (
            &mut BackgroundColor,
            &mut GlobalTransform,
            &mut Item,
        ),
        Without<Slot>,
    >,
    mut cells_query: Query<(&mut Slot, &mut GlobalTransform)>,
    interaction: ResMut<InventoryState>,
    mut drop_entity: EventWriter<PlaceItemToCellEvent>
) {
    let (mut color, transform, entity) =
        query.get_mut(interaction.active_entity.unwrap()).unwrap();
    color.0 = Color::linear_rgba(0.0, 0.0, 0.0, 0.);
    // find cell where entity will be dropped
    for (initial_cell, cell_transform) in cells_query.iter_mut() {
        let x_min = cell_transform.affine().translation.x - CELL_SIZE / 2.;
        let y_min = cell_transform.affine().translation.y - CELL_SIZE / 2.;
        let x_max = cell_transform.affine().translation.x + CELL_SIZE / 2.;
        let y_max = cell_transform.affine().translation.y + CELL_SIZE / 2.;
        let (ico_x, ico_y) = entity.icon_info.bounding_box_size();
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
            drop_entity.send(PlaceItemToCellEvent {
                parent_cell: initial_cell.id,
                entity: interaction.active_entity.unwrap(),
            });
            return;
        }
    }
    drop_entity.send(PlaceItemToCellEvent {
        parent_cell: interaction.old_slot.unwrap(),
        entity: interaction.active_entity.unwrap(),
    });
}

pub(super) fn rotate(
    mut query: Query<
        (
            &mut Transform,
            &mut Item,
        ),  
    >,
    interaction: ResMut<InventoryState>,
    input : Res<ButtonInput<KeyCode>>,
    keyboard_config: Res<KeyBoardConfig>,
) {
    if input.just_pressed(keyboard_config.rotate_icon) {
        let (mut transform, mut entity) = query.get_mut(interaction.active_entity.unwrap()).unwrap();
        entity.icon_info.rotate();
        transform.rotation = Quat::from_rotation_z(entity.icon_info.angle());
    }
}

pub fn collision_start(
    mut collision_started: EventReader<CollisionStarted>,
    environment_inv: Query<Entity,With<EnvironmentContainerMarker>>,
    mut item_query: Query<(&mut Item, &mut Sprite), Without<ItemSlot>>,
    mut player_query: Query<&mut Player>,
    parent_query: Query<&Parent>,
    mut add_to_inv_event: EventWriter<AddEntityToEnvInvEvent>,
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
            if let Ok((item, sprite)) = item_query.get_mut(parent.get()) {
                if player_query.get_mut(player).is_ok() {
                    add_to_inv_event.send(AddEntityToEnvInvEvent {
                        item: item.clone(),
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
    

}

pub fn collision_end(
    mut remove_from_inv_event: EventWriter<RemoveEntityFromInvEvent>,
    mut item_with_marker: Query<(Entity, &ItemLink)>,
    mut collision_ended: EventReader<CollisionEnded>,
    environment_inv: Query<Entity,With<EnvironmentContainerMarker>>,
    parent_query: Query<&Parent>,
    mut item_query: Query<(&mut Item, &mut Sprite), Without<ItemSlot>>,
    mut player_query: Query<&mut Player>,
){
    #[allow(clippy::too_many_arguments)]
    fn handle_collision_end(
        entity: Entity,
        player: Entity,
        parent_query: &Query<&Parent>,
        item_query: &mut Query<(&mut Item, &mut Sprite), Without<ItemSlot>>,
        item_with_marker: &mut Query<(Entity, &ItemLink)>,
        player_query: &mut Query<&mut Player>,
        environment_inv: Entity,
        remove_from_inv_event: &mut EventWriter<RemoveEntityFromInvEvent>,
    ) {
        if let Ok(parent) = parent_query.get(entity) {
            if let Ok((item, _)) = item_query.get_mut(parent.get()) {
                if player_query.get_mut(player).is_ok() {
                    for (check_parent, marker) in item_with_marker.iter() {
                        if marker.parent == parent.get() {
                            remove_from_inv_event.send(RemoveEntityFromInvEvent {
                                entity_id: check_parent,
                                inventory: environment_inv,
                            });
                        }
                    }
                    info!("Item dropped: {}", item.name);
                }
            }
        }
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
