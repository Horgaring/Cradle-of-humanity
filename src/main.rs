use std::fs;

use avian2d::{prelude::{Collider, Gravity, PhysicsDebugPlugin}, PhysicsPlugins};
use bevy::{prelude::*, window::WindowResolution};
use time_is_up::{bundles::{ItemBundle, PhysicsBundle, SensorBundle}, config::KeyBoardConfig, inventory::container::InventiryPlugin, models::entity::{IconInfo, Item, Rotate}, player::{Player, PlayerPlugin}};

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
        }),
        // TODO: Add inventory plugin once implemented
        InventiryPlugin,
        PhysicsPlugins::default(),
            PhysicsDebugPlugin::default(),
            PlayerPlugin,
        ))
        .insert_resource(Gravity::ZERO)
        .add_systems(Startup, (setup));
        
    if !fs::exists(KEYBOARD_CONFIG_PATH).unwrap_or(false) {
        warn!("Keyboard config file not found at: {}", KEYBOARD_CONFIG_PATH);
        app.insert_resource(KeyBoardConfig::generate_default(KEYBOARD_CONFIG_PATH));
    }
    else
    {
        info!("Keyboard config file found at: {}", KEYBOARD_CONFIG_PATH);
        let config = KeyBoardConfig::load_from_file(KEYBOARD_CONFIG_PATH).unwrap();
        app.insert_resource(config);
    }
    app.run();
}
fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut textures: ResMut<Assets<TextureAtlasLayout>>
) {
    let texture_atlas = TextureAtlasLayout::from_grid(UVec2::new(32,32), 1, 2, None, None);

    let pistol = asset_server.load::<Image>("../assets/pistols.png");
    commands.spawn((ItemBundle{
        physics_bundle: PhysicsBundle{
            sprite: Sprite{
                image: pistol,
                texture_atlas: Some(TextureAtlas{
                    layout: textures.add(texture_atlas),
                    index: 0,
                }),
                custom_size: Some(Vec2::new(50.0, 50.0)),
                ..default()
            },
            collider: Collider::capsule(25.0, 0.0),
            transform: Transform::from_xyz(200.0, 0.0, 0.0),
            ..default()
        },
        item: Item{
            icon_info: IconInfo { x: 2, y: 2, rotation: Rotate::Right },
            name: "Test",
            strength: 10,
            max_strength: 10,
        }
    },
    ))
    .with_children(|parent| {
        parent.spawn(SensorBundle::default());
    });
    commands.spawn(SpriteBundle{
        sprite: Sprite {
            custom_size: Some(Vec2::new(100.0, 100.0)),
            ..default()
        },
        transform: Transform::from_xyz(100.0, 100.0, 0.0),
        ..default()
    });
}
