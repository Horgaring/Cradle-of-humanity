use bevy::{ 
    app::{App, Plugin, Startup}, color::Color, input::common_conditions::{input_just_pressed, input_just_released}, prelude::*, ui::widget::NodeImageMode, utils::default};
use crate::{models::entity::{Item, ItemSlot, Slot}, player::Player};
use crate::models::entity::IconInfo;
use crate::inventory::handles::Interaction;
use super::{bundles::ItemSlotBundle, handles::*};

const INVENTORY_MAX_WIDTH: i32 = 10;
pub const CELL_SIZE: f32 = 60.;
pub struct InventiryPlugin;

/// Event to add an entity to the inventory
#[derive(Event)]
pub struct AddEntityToInvEvent{
    pub inventory: Entity,
    pub item: Item,
    pub texture: Handle<Image>,
    pub texture_atlas: Option<TextureAtlas>
}
/// Event to add an entity to the environment inventory
#[derive(Event)]
pub struct AddEntityToEnvInvEvent{
    pub inventory: Entity,
    pub item: Item,
    pub parent_item: Entity,
    pub texture: Handle<Image>,
    pub texture_atlas: Option<TextureAtlas>
}

/// Trait for events that add items to an inventory
pub trait InventoryAddEvent: Event {
    fn get_inventory(&self) -> Entity;
    fn get_item(&self) -> Item;
    fn create_bundle(&self) -> impl Bundle;
}

impl InventoryAddEvent for AddEntityToInvEvent {
    fn get_inventory(&self) -> Entity {
        self.inventory
    }
    fn get_item(&self) -> Item {
        self.item
    }
    fn create_bundle(&self) -> impl Bundle {
        let IconInfo { x, y, .. } = self.item.icon_info;
        (
            ItemSlotBundle::new(x as i32, y as i32, self.texture.clone(), self.texture_atlas.clone(), CELL_SIZE),
            self.item.clone(),

        )
    }
}

impl InventoryAddEvent for AddEntityToEnvInvEvent {
    fn get_inventory(&self) -> Entity {
        self.inventory
    }
    fn get_item(&self) -> Item {
        self.item.clone()
    }
    fn create_bundle(&self) -> impl Bundle {
        let IconInfo { x, y, .. } = self.item.icon_info;
        (
            ItemSlotBundle::new(x as i32, y as i32, self.texture.clone(), self.texture_atlas.clone(), CELL_SIZE),
            self.item.clone(),
            LinkedItem{parent: self.parent_item},
        )
    }
}

impl Plugin for InventiryPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, init_inventory_ui)
            .add_event::<DropEntityToCellEvent>()
            .add_event::<AddEntityToInvEvent>()
            .add_event::<AddEntityToEnvInvEvent>()
            .add_event::<RemoveEntityFromInvEvent>()
            .add_systems(Update, (
                open_inventory_window
                    .run_if(input_just_pressed(KeyCode::KeyI)),
                grab_entity
                    .run_if(Player::is_inv_open),
                drop_entity
                    .run_if(Interaction::is_active)
                    .run_if(input_just_released(MouseButton::Left)),
                rotate
                    .run_if(Player::is_inv_open)
                    .run_if(input_just_pressed(KeyCode::KeyR)),
                add_to_inventory::<AddEntityToInvEvent>,
                add_to_inventory::<AddEntityToEnvInvEvent>,
                //colorize_not_free,
                place_entity_to_inventory,
                pickup_item,
                remove_from_inventory
            ));
            //.init_schedule(PrepareUpdate);
    }
}
#[derive(Component)]
pub struct UI;
#[derive(Component)]
pub struct InventoryContainer  {
    width: i32,
    height: i32,
    pub items: Vec<Vec<Entity>>,
}
#[derive(Component)]
pub struct EnvironmentContainerMarker{}

#[derive(Component)]
pub struct LinkedItem{pub parent: Entity}

impl InventoryContainer  {
    pub fn new(width:i32, height: i32) -> Self {
        if width > INVENTORY_MAX_WIDTH {
            panic!("Inventory width must be less than {}", INVENTORY_MAX_WIDTH)
            
        }
        let items = Vec::new();
        InventoryContainer { width, height, items  }
    }
}
fn init_inventory_ui(
    mut commands: Commands,
    mut event_writer: EventWriter<AddEntityToInvEvent>,
) {
    let ui = commands.spawn((Node {
            display: Display::None,
            width: Val::Vw(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceAround,
            ..default()
        },
        BackgroundColor(Color::linear_rgba(0.0, 0.0, 0.0, 0.5).into()),
        UI{}
    )).id();

    // Create the environment inventory
    let environment_side_id = commands.spawn((
        Node {
            width: Val::Px(600.0),
            overflow: Overflow::clip_y(),
            ..default()
        },
    )).id();

    let mut environment_container = InventoryContainer::new(10, 5);
    // The ID of the environment inventory, which is a container for all items on the ground.
    let environment_inv_id = commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(environment_container.height as f32 * CELL_SIZE),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            ..default()
        },
        EnvironmentContainerMarker{},
    )).id();
    
    create_grid((environment_inv_id,&mut environment_container), &mut commands);
    commands.entity(environment_inv_id).insert(environment_container);
    commands.entity(environment_side_id).add_children(&[environment_inv_id]);

    // create equipment inventory
    let child2 = commands.spawn((Node {
            width: Val::Px(400.0),
            ..default()
    })).id();

    // create player inventory
    let mut player_inv_node = commands.spawn((Node{
            width: Val::Px(600.0),
            height: Val::Percent(100.0),
            overflow: Overflow::clip_y(),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            ..default()
        },
        BackgroundColor(Color::linear_rgba(0.0, 0.0, 1.0, 0.5).into()),
    
    )).id();

    // Then set up the parent-child relationship
    commands.entity(ui).add_children(&[environment_side_id, child2, player_inv_node]);
    
    // Finally insert the resource
    commands.insert_resource(Interaction::new(ui)); 

    let mut player_inv = InventoryContainer::new(10, 5);
    let player_inv_id = commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(player_inv.height as f32 * CELL_SIZE),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            ..default()
        },
    )).id();
    
    create_grid((player_inv_id,&mut player_inv), &mut commands);
    commands.entity(player_inv_id).insert(player_inv);
    commands.entity(player_inv_node).add_children(&[player_inv_id]);
}
    




fn create_grid(
    inventory : (bevy::prelude::Entity,&mut InventoryContainer),
    commands: &mut Commands,
) {
    
    commands.entity(inventory.0).with_children(|parent| {
        for y in 0..inventory.1.height   {
            inventory.1.items.push(Vec::new());
            for x in 0..inventory.1.width   {
                let mut entity_commands =parent.spawn((Node {
                        border: UiRect::new(Val::Px(1.0), Val::Px(1.0), Val::Px(1.0), Val::Px(1.0)),
                        width: Val::Px(CELL_SIZE),
                        height: Val::Px(CELL_SIZE),
                        ..default()
                    },                    
                    BackgroundColor(Color::linear_rgba(0.0, 0.0, 0.0, 0.5).into()),
                )); 
                let cell = Slot { id: entity_commands.id(), x, y, item: None, is_free: true ,inventory: inventory.0};
                
                
                inventory.1.items[y as usize].push(cell.id);
                entity_commands.insert(cell);
            }
        }
    });
}

fn open_inventory_window(
    mut query: Query<&mut Node,  With<UI>>,
    mut player_query: Query<&mut Player>,
) {
    let mut player = player_query.single_mut();
    
    let mut style = query.single_mut();
    if style.display == Display::None {
        style.display = Display::Flex;
        player.inv_open = true;
    } else {
        style.display = Display::None;
        player.inv_open = false;
        
    }
        
    
}
fn colorize_not_free(
    mut query: Query<(&mut BackgroundColor, &Slot)>,
) {
    for (mut color, slot) in query.iter_mut() {
        if !slot.is_free {
            color.0 = Color::linear_rgba(1.0, 0.0, 0.0, 1.);
        } else {
            color.0 = Color::linear_rgba(0.0, 0.0, 0.0, 0.);
        }
    }
}