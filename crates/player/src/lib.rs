use avian2d::prelude::{Collider, GravityScale, LinearVelocity, LockedAxes, RigidBody};
use bevy::{
    input::mouse::MouseWheel,
    prelude::*,
};
use coh_config::KeyBoardConfig;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_player)
            .add_systems(Update, (
                player_movement,
                zoom_scale,
                ));
    }
}

#[derive(Component)]
pub struct Camera;

#[derive(Component, Default)]
pub struct Player {
    pub speed: f32,
    pub hp: i32,
    pub stamina: f32,
    pub stamina_regen: f32,
    pub stamina_regen_timer: Timer,
    pub inv_open: bool,
}
impl Player {
    pub fn is_inv_open(
        player : Query<&Player>,
    ) -> bool {
        player.single().inv_open
    }
}

// #[derive(Component)]
// pub struct AnimationConfig {
//     idle_sprite_index: usize,
//     first_sprite_index: usize,
//     last_sprite_index: usize,
//     frame_timer: Timer,
//     animation_state: AnimationState,
// }
// #[derive(PartialEq)]
// enum AnimationState {
//     Idle = 0,
//     Walk = 1,
//     //Run = 2,
//     //Jump = 3,
// }

// impl AnimationConfig {
//     fn new(idle: usize, first: usize, last: usize, fps: u8) -> Self {
//         Self {
//             idle_sprite_index: idle,
//             first_sprite_index: first,
//             last_sprite_index: last,
//             frame_timer: Self::timer_from_fps(fps),
//             animation_state: AnimationState::Idle,
//         }
//     }

//     fn timer_from_fps(fps: u8) -> Timer {
//         Timer::new(
//             Duration::from_secs_f32(1.0 / (fps as f32)),
//             TimerMode::Repeating,
//         )
//     }
// }

// fn execute_animations(
//     time: Res<Time>,
//     mut query: Query<(&mut AnimationConfig, &mut Sprite)>,
// ) {
//     for (mut config, mut sprite) in &mut query {
//         let atlas = sprite.texture_atlas.as_mut().unwrap();
//         if config.animation_state == AnimationState::Idle {
//             if atlas.index != config.idle_sprite_index {
//                 atlas.index = config.idle_sprite_index;
//             }
//             return;
//         }

//         if config.animation_state == AnimationState::Walk {
//             if atlas.index <= config.first_sprite_index
//                 || atlas.index >= config.last_sprite_index
//             {
//                 atlas.index = config.first_sprite_index;
//             }
//             config.frame_timer.tick(time.delta());
//             if config.frame_timer.just_finished() {
//                 atlas.index = if atlas.index == config.last_sprite_index {
//                     config.first_sprite_index
//                 } else {
//                     atlas.index + 1
//                 };
//             }
//         }
//     }
// }

const PLAYER_SPRITE: &str = "../assets/character.png";

fn setup_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut textures: ResMut<Assets<TextureAtlasLayout>>,
) {
    let texture_atlas = TextureAtlasLayout::from_grid(UVec2::new(32,32), 3, 1, None, None);

    let texture_atlas_handle = textures.add(texture_atlas);
    //let animation_config = AnimationConfig::new(0, 6, 11, 10);
    commands
        .spawn((
            Player {
                speed: 20.0,
                hp: 100,
                stamina: 100.0,
                stamina_regen: 10.0,
                ..default()
            },
            RigidBody::Dynamic,
            Collider::capsule(5.0, 20.0),
            LinearVelocity::ZERO,
            LockedAxes::ROTATION_LOCKED,
            GravityScale(1.0),
            Sprite {
                custom_size: Some(Vec2::new(32.0, 32.0)),
                image: asset_server.load(PLAYER_SPRITE),
                texture_atlas: Some(TextureAtlas {
                    layout: texture_atlas_handle,
                    index: 0,
                }),
                flip_x: false,
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 0.0),
            //animation_config,
        ))
        .with_children(|parent| {
            parent.spawn((
                Camera,
                Camera2d,
                Transform::from_xyz(0.0, 0.0, 0.0),
                IsDefaultUiCamera
            ));
        });
}

fn player_movement(
    input: Res<ButtonInput<KeyCode>>,
    keyboard_config: Res<KeyBoardConfig>,
    mut query: Query<(&mut Sprite, &mut LinearVelocity, &Player)>,
) {
    if query.is_empty() { return; }
    let (mut sprite, mut velocity, player) = query.single_mut();
    let index = &mut sprite.texture_atlas.as_mut().unwrap().index;
    let mut movement = Vec2::ZERO;

    if input.pressed(keyboard_config.forward) {
        movement.y += 1.0 * player.speed;
        *index = 2;
    }
    if input.pressed(keyboard_config.backward) {
        movement.y -= 1.0 * player.speed;
        *index = 0;
    }  
    if input.pressed(keyboard_config.left) {
        movement.x -= 1.0 * player.speed;
        *index = 1;
        sprite.flip_x = true;
    }
    if input.pressed(keyboard_config.right) {
        movement.x += 1.0 * player.speed;
        *(&mut sprite.texture_atlas.as_mut().unwrap().index) = 1;
        sprite.flip_x = false;
    }

    // Normalize the movement vectorif movement != Vec2::ZERO {
    //     movement = movement.normalize();
    //     anim_config.animation_state = AnimationState::Walk;
    // } else {
    //     anim_config.animation_state = AnimationState::Idle;
    // }ize();
    //     anim_config.animation_state = AnimationState::Walk;
    // } else {
    //     anim_config.animation_state = AnimationState::Idle;
    // }

    // Set the velocity
    velocity.0 = movement * player.speed;
}
fn zoom_scale(
    mut query_camera: Query<&mut OrthographicProjection, With<Camera>>,
    mut event: EventReader<MouseWheel>,
) {
    let mut projection = query_camera.single_mut();
    for event in event.read() {
        if event.y < 0.0 {
            projection.scale /= 1.25;
        } else {
            projection.scale *= 1.25;
        }
        
    }
}
