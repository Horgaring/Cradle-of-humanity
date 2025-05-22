pub mod resources;
mod cursor;
mod hand;
use avian2d::prelude::{Collider, GravityScale, LinearVelocity, RigidBody};
use bevy::{
    input::mouse::MouseWheel,
    prelude::*,
};
use coh_common::{line::{Line, LineRenderingPlugin}, InHandItemSprite};
use coh_config::KeyBoardConfig;
use cursor::{draw_cursor, update_cursor};
use hand::{aiming, show_item_in_hand};
use resources::{PlayerDirection, PlayerState};


pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (setup_player,draw_cursor))
            .insert_resource(PlayerState::default())
            .add_plugins(LineRenderingPlugin)
            .add_systems(Update, (
                player_movement,
                zoom_scale,
                show_item_in_hand
                    .after(player_movement),
                aiming,
                update_cursor,
                ).run_if(Player::is_not_inv_open))
            .add_systems(PostUpdate, player_look);
            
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

    pub fn is_not_inv_open(
        player : Query<&Player>,
    ) -> bool {
        !player.single().inv_open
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

const PLAYER_SPRITE: &str = "./character.png";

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
                speed: 200.0,
                hp: 100,
                stamina: 100.0,
                stamina_regen: 10.0,
                ..default()
            },
            RigidBody::Kinematic,
            Collider::capsule(5.0, 20.0),
            LinearVelocity::ZERO,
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
            Transform::from_xyz(0.0, 0.0, 1.0),
            //animation_config,
        ))
        .with_children(|parent| {
            parent.spawn((
                Camera,
                Camera2d,
                Transform::from_xyz(0.0, 0.0, 0.0),
                IsDefaultUiCamera
            ));
            parent.spawn((
                Sprite::default(),
                Transform::from_xyz(0.0, -5.0, 1.1)
                    .with_scale(Vec3::new(0.5, 0.5, 0.5)),
                InHandItemSprite,
            ));
            parent.spawn((
                Line {
                    points: vec![Vec2::new(0., 0.), Vec2::new(0., 0.)],
                    colors: vec![Color::WHITE.into(), Color::WHITE.into()],
                    thickness: 0.5,
                },
                Visibility::Hidden,
            ));
        });
    
}

fn player_movement(
    input: Res<ButtonInput<KeyCode>>,
    keyboard_config: Res<KeyBoardConfig>,
    mut query: Query<(&mut LinearVelocity, &Player)>,
    mut player_state: ResMut<PlayerState>,
) {
    let (mut velocity, player) = query.single_mut();
    let mut movement = Vec2::ZERO;

    if input.pressed(keyboard_config.forward) {
        movement.y += 1.0;
        player_state.direction = PlayerDirection::Forward;
    }
    if input.pressed(keyboard_config.backward) {
        movement.y -= 1.0;
        player_state.direction = PlayerDirection::Backward;
    }  
    if input.pressed(keyboard_config.left) {
        movement.x -= 1.0;
        player_state.direction = PlayerDirection::Left;
    }
    if input.pressed(keyboard_config.right) {
        movement.x += 1.0;
        player_state.direction = PlayerDirection::Right;
    }

    velocity.0 = movement * player.speed;
}

pub fn player_look(
    player_state: ResMut<PlayerState>,
    mut q_player: Query<&mut Sprite, With<Player>>,

){
    let Ok(mut sprite) = q_player.get_single_mut() else {
        return;
    };
    let index = &mut sprite.texture_atlas.as_mut().unwrap().index;


    match player_state.direction {
        PlayerDirection::Forward => {
            *index = 2;
        },
        PlayerDirection::Backward => {
            *index = 0;
        },
        PlayerDirection::Left => {
            *index = 1;
            sprite.flip_x = true;
        },
        PlayerDirection::Right => {
            *index = 1;
            sprite.flip_x = false;
        },
    }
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


