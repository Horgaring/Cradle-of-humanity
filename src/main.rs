use bevy::{prelude::*, window::WindowResolution};
use map::{noise::PerlinNoise, resources::GameMap, spawn::spawn_map};
use time_is_up::{inventory::container::InventiryPlugin, player::PlayerPlugin};


fn main() {
    
    App::new()
        // Enable physics
        
        .add_plugins((
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                      title: "Time's Up".to_string(),
                      resizable: false,
                      resolution: WindowResolution::new(1920.0, 1080.0),
                      fit_canvas_to_parent: true,
                      prevent_default_event_handling: true,
                      resize_constraints: WindowResizeConstraints {
                        min_width: 1400.0,
                        min_height: 1000.0,
                        ..default()
                      },

                      ..default()
                    }),
                    
                    ..default()
                }),
            InventiryPlugin,
            PlayerPlugin,
        ))
        .add_systems(Startup, (setup))
        .run();
    
    
}
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut Windows: Query<&Window>,
    textures: Res<AssetServer>,
) {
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



