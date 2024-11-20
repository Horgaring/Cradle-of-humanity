use bevy::{ app::{App, Plugin, Startup}, color::Color, input::common_conditions::{input_just_pressed, input_just_released}, prelude::*, transform::commands, utils::default};
use crate::{models::entity::{Cell, Entity, EntityCell}, player::Player};
use super::{grab_drop::{drop_entity, grab_entity, Interaction}, shedule::PrepareUpdate};


const INVENTORY_MAX_WIDTH: usize = 10;
pub const CELL_SIZE: f32 = 60.;
pub struct InventoryContainer {
    items: Vec<Entity>,
}

pub struct InventiryPlugin;

impl Plugin for InventiryPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, init_inventory_ui)
            .add_systems(Update, (
                open_inventory_window
                    .run_if(input_just_pressed(KeyCode::KeyI)),
                grab_entity
                    .run_if(Player::is_inv_open),
                drop_entity
                    .run_if(Interaction::is_active)
                    .run_if(input_just_released(MouseButton::Left)),))
            
            .insert_resource(Interaction{active_entity: None, offset: Vec2::new(0., 0.)});
            //.init_schedule(PrepareUpdate);
    }
}
#[derive(Component)]
pub struct InventoryUI;
#[derive(Component)]
pub struct PlayerInventory {
    width: usize,
    height: usize,
    items: Vec<Vec<Cell>>,
}
#[derive(Component)]
struct InventoryGrid {
    
}

impl PlayerInventory {
    pub fn new(width:usize, height: usize) -> Self {
        if width > INVENTORY_MAX_WIDTH {
            panic!("Inventory width must be less than {}", INVENTORY_MAX_WIDTH)
            
        }
        let items = Vec::new();
        PlayerInventory { width, height, items  }
    }
}
fn init_inventory_ui(
    mut commands: Commands,
) {
    commands.spawn((NodeBundle {
        style: Style {
            
            display: Display::None,
            width: Val::Vw(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceAround,
            ..default()
        },
        background_color: Color::linear_rgba(0.0, 0.0, 0.0, 0.5).into(),
        ..default()
    },InventoryUI{}))
    .with_children(|parent| {
        parent.spawn(NodeBundle {
            style: Style {
                width: Val::Px(600.0),
                overflow: Overflow::clip_y(),
                ..default()
            },
            background_color: Color::linear_rgba(0.0, 1.0, 0.0, 0.5).into(),
            ..default()
        });
        parent.spawn(NodeBundle {
            style: Style {
                width: Val::Px(400.0),

                ..default()
            },
            background_color: Color::linear_rgba(1.0, 0.0, 0.0, 0.5).into(),
            ..default()
        });
        let mut player_inv = PlayerInventory::new(10, 2);
        let mut player_inv_node = parent.spawn((NodeBundle {
            style: Style {

                width: Val::Px(600.0),
                height: Val::Percent(100.0),
                overflow: Overflow::clip_y(),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            background_color: Color::linear_rgba(0.0, 0.0, 1.0, 0.5).into(),
            ..default()
        },
        ));
        player_inv_node.with_children(|parent| {
            create_grid(&mut player_inv, parent);
        });
        player_inv_node.insert(player_inv);

        //test grabbable sprite
        let mut entity = parent.spawn(ImageBundle {
            //image: UiImage::new(asset_server.load("branding/bevy_logo_dark_big.png")),
            style: Style {
                height: Val::Px(CELL_SIZE),
                width: Val::Px(CELL_SIZE),
                position_type: PositionType::Absolute,
                
                ..default()
            },
            background_color: Color::linear_rgba(0.0, 0.0, 0.0, 1.).into(),
            ..default()
        });
        let id = entity.id();
        entity.insert(EntityCell{id});
    });

}

fn create_grid(
    inventory : &mut PlayerInventory,
    parent: &mut ChildBuilder,
) {
    
    parent.spawn(NodeBundle {
        style: Style {
            width: Val::Percent(100.0),
            height: Val::Px(inventory.height as f32 * CELL_SIZE),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            ..default()
        },
        background_color: Color::linear_rgba(0.0, 0.0, 0.0, 0.5).into(),
        //InventoryGrid{},
        ..default()
    }).with_children(|parent| {
        for  y in 0..inventory.height  {
            inventory.items.push(Vec::new());
            for x in 0..inventory.width   {
                let mut entity_commands =parent.spawn(NodeBundle {
                    border_color: Color::linear_rgb(0.0, 0.0, 0.0).into(),
                    style: Style {
                        border: UiRect::new(Val::Px(1.0), Val::Px(1.0), Val::Px(1.0), Val::Px(1.0)),
                        width: Val::Px(CELL_SIZE),
                        height: Val::Px(CELL_SIZE),
                        ..default()
                    },
                    
                    ..default()
                },);
                let cell = Cell { id: entity_commands.id(), x, y, entity: None, is_free: true };
                inventory.items[y].push(cell);
                entity_commands.insert(cell);
            }
        }
    });
}

fn open_inventory_window(
    mut query: Query<&mut Style,  With<InventoryUI>>,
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


