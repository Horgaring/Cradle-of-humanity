use bevy::{prelude::*, window::WindowResolution};
use time_is_up::{inventory::container::InventiryPlugin, player::{execute_animations, player_movement, setup_player, zoom_scale, Player}};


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
            InventiryPlugin
        ))
        .add_systems(Startup, (setup, setup_player))
        .add_systems(Update, (player_movement,zoom_scale.run_if(Player::is_inv_open),window_resized))
        .add_systems(Update, execute_animations)
        .run();
    
    
}
fn window_resized(
    mut windows: Query<&Window>,
    mut event_reader: EventReader<bevy::window::WindowResized>,
) {
    for event in event_reader.read() {
        info!("Resized {}", event.width);
        info!("Resized height {}", event.height);

        let  window = windows.single_mut();
        info!("logical {}",window.resolution.size());
        info!("physical {}",window.physical_size());
    }
}
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut Windows: Query<&Window>,
) {
    commands.spawn(SpriteBundle{
        
        sprite: Sprite {
            custom_size: Some(Vec2::new(100.0, 100.0)),
            ..default()
        },
        transform: Transform::from_xyz(100.0, 100.0, 0.0),
        ..default()
    });

}



