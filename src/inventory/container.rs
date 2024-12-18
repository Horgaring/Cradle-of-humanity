use bevy::{ 
    app::{App, Plugin, Startup},
    color::Color, 
    input::common_conditions::{input_just_pressed, input_just_released}, 
    prelude::*, 
    utils::default};
use crate::{models::entity::{Slot, Item}, player::Player};
use crate::models::entity::IconInfo;
use crate::inventory::handles::Interaction;
use super::handles::*;

const INVENTORY_MAX_WIDTH: i32 = 10;
pub const CELL_SIZE: f32 = 60.;
pub struct InventiryPlugin;

#[derive(Event)]
pub struct AddEntityToInvEvent{
    pub inventory: Entity,
    pub entity: Item,
}
impl Plugin for InventiryPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, init_inventory_ui)
            .add_event::<DropEntityToCellEvent>()
            .add_event::<AddEntityToInvEvent>()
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
                add_to_inventory,
                //colorize_not_free,
                place_entity_to_inventory,
                pickup_item,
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
    pub items: Vec<Vec<bevy::prelude::Entity>>,
}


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
    let mut ui = commands.spawn((Node {
            display: Display::None,
            width: Val::Vw(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceAround,
            ..default()
        },
        BackgroundColor(Color::linear_rgba(0.0, 0.0, 0.0, 0.5).into()),
        UI{}
    ));
    let id = ui.id();
    ui.commands().insert_resource(Interaction::new(id)); 

    ui.with_children(|parent| {
        parent.spawn((Node {
                width: Val::Px(600.0),
                overflow: Overflow::clip_y(),
                ..default()
            },
            BackgroundColor(Color::linear_rgba(0.0, 1.0, 0.0, 0.5).into()),
        ));;
        parent.spawn((Node {
                width: Val::Px(400.0),
                ..default()
            },
            BackgroundColor(Color::linear_rgba(1.0, 0.0, 0.0, 0.5).into()),
        ));
        let mut player_inv = InventoryContainer::new(10, 5);
        let mut player_inv_node = parent.spawn((Node{
                width: Val::Px(600.0),
                height: Val::Percent(100.0),
                overflow: Overflow::clip_y(),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            BackgroundColor(Color::linear_rgba(0.0, 0.0, 1.0, 0.5).into()),
        
        ));
        let player_inv_id   = player_inv_node.id();
        player_inv_node.with_children(|parent| {
            create_grid((player_inv_id,&mut player_inv), parent);
        });
        player_inv_node.insert(player_inv);

        
        for _ in 0..2 {
            event_writer.send(AddEntityToInvEvent{
                inventory: player_inv_id,
                entity: crate::models::entity::Item{
                    name: "test",
                    strength: 1,
                    max_strength: 1,
                    icon_info: IconInfo{
                        x: 2,
                        y: 1,
                        rotation: crate::models::entity::Rotate::Right
                    }
                }
            }); 
        }
        for _ in 0..3 {
            event_writer.send(AddEntityToInvEvent{
                inventory: player_inv_id,
                entity: crate::models::entity::Item{
                    name: "test",
                    strength: 1,
                    max_strength: 1,
                    icon_info: IconInfo{
                        x: 4,
                        y: 2,
                        rotation: crate::models::entity::Rotate::Right
                    }
                }
            }); 
        }
    }    
    );
}
    




fn create_grid(
    inventory : (bevy::prelude::Entity,&mut InventoryContainer),
    parent: &mut ChildBuilder,
) {
    
    parent.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(inventory.1.height as f32 * CELL_SIZE),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            ..default()
        },
    )).with_children(|parent| {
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