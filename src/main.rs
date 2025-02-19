use bevy::{prelude::*, window::WindowResolution};
use map::{noise::PerlinNoise, resources::GameMap, spawn::spawn_map};
use std::fs;

use avian2d::{prelude::{Collider, Gravity, PhysicsDebugPlugin}, PhysicsPlugins};
use bevy_inspector_egui::quick::WorldInspectorPlugin;
use coh_config::KeyBoardConfig;
use coh_inventory::container::InventiryPlugin;
use coh_item::{bundles::{PhysicsBundle, SensorBundle}, manager::ItemManager};
use coh_player::PlayerPlugin;

const KEYBOARD_CONFIG_PATH: &str = "./keyboard-config.json";

fn main() {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
        .set(ImagePlugin::default_nearest())
        .set(WindowPlugin {        
            primary_window: Some(Window {
                title: "Cradle of Humanity".to_string(),
                resolution: WindowResolution::new(1920.0, 1080.0)
                    .with_scale_factor_override(1.), // Adjust this value to change UI scale
                ..default()
            }),
            ..default()
        }).set(AssetPlugin{
            file_path: "data/assets".to_string(),
            ..default()
        }),
        
        // TODO: Add inventory plugin once implemented
        InventiryPlugin,
        WorldInspectorPlugin::new(),
        PhysicsPlugins::default(),
            PhysicsDebugPlugin::default(),
            PlayerPlugin,
        ))
        .insert_resource(ItemManager::load_items("./data/items").unwrap())
        .insert_resource(Gravity::ZERO)
        .add_systems(Startup, (setup));
        
    if !fs::exists(KEYBOARD_CONFIG_PATH).unwrap_or(false) {
        warn!("Keyboard config file not found at: {}", KEYBOARD_CONFIG_PATH);
        app.insert_resource(KeyBoardConfig::generate_default(KEYBOARD_CONFIG_PATH));
    }
    else
    {
        info!("Keyboard config file found at: {}", KEYBOARD_CONFIG_PATH);
        match KeyBoardConfig::load_from_file(KEYBOARD_CONFIG_PATH) {
            Ok(config) => {
                app.insert_resource(config);
            },
            Err(err) => {
                error!("Failed to load keyboard config: {}", err);
                app.insert_resource(KeyBoardConfig::generate_default(KEYBOARD_CONFIG_PATH));
            }
        }
    }
    app.run();
}
fn setup(
    mut commands: Commands,
    textures: Res<AssetServer>,
    mut item_manager: ResMut<ItemManager>,
) {
    let item_data = item_manager.get_item_by_id("glock_17").unwrap();
    let pistol = textures.load::<Image>(item_data.icon_path.to_string());
    let mut test_pistol = commands.spawn(
        PhysicsBundle{
            sprite: Sprite{
                image: pistol,
                texture_atlas: Some(TextureAtlas{
                    layout: textures.add(item_data.get_atlas_layout()),
                    index: item_data.get_index(),
                }),
                custom_size: Some(Vec2::new(50.0, 50.0)),
                ..default()
            },
            collider: Collider::capsule(25.0, 0.0),
            transform: Transform::from_xyz(200.0, 0.0, 0.0),
            ..default()
        }
    );
    test_pistol.insert(Name::new("test_pistol"));
    test_pistol.with_children(|parent| {
        parent.spawn(SensorBundle::default());
    });
    
    ItemManager::insert_item_into_entity(item_data,test_pistol);
    commands.spawn(SpriteBundle{
        sprite: Sprite {
            custom_size: Some(Vec2::new(100.0, 100.0)),
            ..default()
        },
        transform: Transform::from_xyz(100.0, 100.0, 0.0),
        ..default()
    });

    let mut game_map = GameMap::new((112, 112));
    game_map.generate_map(&PerlinNoise::new(256), 3.0);
    spawn_map(commands, textures.load("../assets/Grass-Spritesheet(1).png"), &game_map, textures);

}
