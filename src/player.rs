use std::time::Duration;

use avian3d::parry::shape;
use bevy::{
    ecs::event,
    input::mouse::{self, MouseWheel},
    prelude::*,
    render::texture,
};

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

#[derive(Component)]
pub struct AnimationConfig {
    idle_sprite_index: usize,
    first_sprite_index: usize,
    last_sprite_index: usize,
    fps: u8,
    frame_timer: Timer,
    animation_state: AnimationState,
}
#[derive(PartialEq)]
enum AnimationState {
    Idle = 0,
    Walk = 1,
    Run = 2,
    Jump = 3,
}

impl AnimationConfig {
    fn new(idle: usize, first: usize, last: usize, fps: u8) -> Self {
        Self {
            idle_sprite_index: idle,
            first_sprite_index: first,
            last_sprite_index: last,
            fps,
            frame_timer: Self::timer_from_fps(fps),
            animation_state: AnimationState::Idle,
        }
    }

    fn timer_from_fps(fps: u8) -> Timer {
        Timer::new(
            Duration::from_secs_f32(1.0 / (fps as f32)),
            TimerMode::Repeating,
        )
    }
}

pub fn execute_animations(
    time: Res<Time>,
    mut query: Query<(&mut AnimationConfig, &mut TextureAtlas)>,
) {
    for (mut config, mut atlas) in &mut query {
        if config.animation_state == AnimationState::Idle {
            if atlas.index != config.idle_sprite_index {
                atlas.index = config.idle_sprite_index;
            }
            return;
        }

        if config.animation_state == AnimationState::Walk {
            if atlas.index <= config.first_sprite_index
                || atlas.index >= config.last_sprite_index
            {
                atlas.index = config.first_sprite_index;
            }
            config.frame_timer.tick(time.delta());
            if config.frame_timer.just_finished() {
                atlas.index = if atlas.index == config.last_sprite_index {
                    config.first_sprite_index
                } else {
                    atlas.index + 1
                };
            }
        }
    }
}

const PLAYER_SPRITE: &str = "../assets/32px_character.png";

pub fn setup_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut textures: ResMut<Assets<TextureAtlasLayout>>,
) {
    let texture_atlas = TextureAtlasLayout::from_grid(UVec2::new(32,32), 6, 2, None, None);

    let texture_atlas_handle = textures.add(texture_atlas);
    let animation_config = AnimationConfig::new(0, 6, 11, 10);
    commands
        .spawn((
            Player {
                speed: 200.0,
                hp: 100,
                stamina: 100.0,
                stamina_regen: 10.0,
                ..default()
            },
            SpriteBundle {
                texture: asset_server.load(PLAYER_SPRITE),
                
                sprite: Sprite {
                    custom_size: Some(Vec2::new(100.0, 100.0)),
                    
                    ..default()
                },

                transform: Transform::from_xyz(0.0, 0.0, 0.0),
                ..default()
            },
            TextureAtlas {
                layout: texture_atlas_handle,
                index: animation_config.idle_sprite_index,
            },
            animation_config,
        ))
        .with_children(|parent| {
            parent.spawn((
                Camera,
                Camera2dBundle {
                    transform: Transform::from_xyz(0.0, 0.0, 0.0),
                    ..default()
                },
                IsDefaultUiCamera
            ));
        });
}
pub fn player_movement(
    time: Res<Time>,
    input: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Sprite,&mut Transform, &mut AnimationConfig, &Player)>,
) {
    let ( mut sprite,mut transform, mut anim_config, player) = query.single_mut();
    if input.pressed(KeyCode::KeyW) {
        transform.translation.y += player.speed * time.delta_seconds();
    }
    if input.pressed(KeyCode::KeyS) {
        transform.translation.y -= player.speed * time.delta_seconds();
    }
    if input.pressed(KeyCode::KeyA) {
        transform.translation.x -= player.speed * time.delta_seconds();
        sprite.flip_x = true;
    }
    if input.pressed(KeyCode::KeyD) {
        transform.translation.x += player.speed * time.delta_seconds();
        sprite.flip_x = false;
    }
    

    if input.any_pressed([KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyD]) {
        anim_config.animation_state = AnimationState::Walk;
    }
    else {
        anim_config.animation_state = AnimationState::Idle;
    }

}
pub fn zoom_scale(
    mut query_camera: Query<&mut OrthographicProjection, With<Camera>>,
    mut event: EventReader<MouseWheel>,
) {
    let mut projection = query_camera.single_mut();
    for event in event.read() {
        if event.y < 0.0 {
            projection.scale /= 1.25;
            info!("Zoom out {}", projection.scale);
        } else {
            projection.scale *= 1.25;
            info!("Zoom in {}", projection.scale);
        }
        
    }
}
