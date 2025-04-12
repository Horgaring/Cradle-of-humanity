use bevy::{ prelude::*, window::WindowResolution };
use coh_ui::UIPlugin;
use map::{ noise::PerlinNoise, resources::GameMap, spawn::spawn_map };
use std::fs;

use avian2d::{ prelude::{ Gravity, PhysicsDebugPlugin }, PhysicsPlugins };
use coh_config::KeyBoardConfig;
use coh_inventory::container::InventiryPlugin;
use coh_item::{ bundles::ItemBuilder, manager::{ItemData, ItemManager} };
use coh_player::PlayerPlugin;

const KEYBOARD_CONFIG_PATH: &str = "./keyboard-config.json";

fn main() {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins.set(ImagePlugin::default_nearest())
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Cradle of Humanity".to_string(),
                    resolution: WindowResolution::new(1920.0, 1080.0).with_scale_factor_override(1.),
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: "data/assets".to_string(),
                ..default()
            }),
        InventiryPlugin,
        PhysicsPlugins::default(),
        PhysicsDebugPlugin::default(),
        PlayerPlugin,
        UIPlugin,
    ))
        .insert_resource(ItemManager::load_items("./data/items").unwrap())
        .insert_resource(Gravity::ZERO)
        .add_systems(Startup, setup);

    if fs::exists(KEYBOARD_CONFIG_PATH).is_err() {
        warn!("Keyboard config file not found at: {}", KEYBOARD_CONFIG_PATH);
        app.insert_resource(KeyBoardConfig::generate_default(KEYBOARD_CONFIG_PATH));
        info!("Keyboard config generated");
    } else {
        info!("Keyboard config file found at: {}", KEYBOARD_CONFIG_PATH);
        match KeyBoardConfig::load_from_file(KEYBOARD_CONFIG_PATH) {
            Ok(config) => {
                app.insert_resource(config);
            }
            Err(err) => {
                error!("Failed to load keyboard config: {}", err);
                app.insert_resource(KeyBoardConfig::generate_default(KEYBOARD_CONFIG_PATH));
                info!("Keyboard config generated");

            }
        }
    }
    app.run();
}

fn setup(
    mut commands: Commands,
    textures: Res<AssetServer>,
    item_manager: ResMut<ItemManager>
) {
    let item_data = item_manager.get_item_by_id("glock_17").unwrap();
    spawn_item(item_data,&mut commands, &textures);
    
    let item_data = item_manager.get_item_by_id("bandage").unwrap();
    spawn_item(item_data,&mut commands, &textures);

    let mut game_map = GameMap::new((112, 112));
    game_map.generate_map(&PerlinNoise::new(256), 3.0);
    spawn_map(commands, textures.load("../assets/Grass-Spritesheet(1).png"), &game_map, textures);
}

fn spawn_item(item_data: &ItemData, mut commands: &mut Commands, textures: &Res<AssetServer>,) {
    let pistol = textures.load::<Image>(item_data.icon_path.to_string());
    let test_pistol = ItemBuilder::new(item_data.get_item())
        .with_sprite(Sprite {
            image: pistol,
            texture_atlas: Some(TextureAtlas {
                layout: textures.add(item_data.get_atlas_layout()),
                index: item_data.get_index(),
            }),
            custom_size: Some(Vec2::new(30.0, 30.0)),
            ..default()
        })
        .spawn(&mut commands);

    ItemManager::insert_item_into_entity(item_data, commands.entity(test_pistol));
}