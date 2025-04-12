use std::f32::consts::PI;
use bevy::{
    ecs::{
        component::Component,
        entity::Entity,
        query::{ With, Without },
        system::{ Query, ResMut },
    },
    math::{ ops::atan2, Quat, Vec2, Vec3Swizzles },
    render::{ camera::Camera, texture::TRANSPARENT_IMAGE_HANDLE, view::Visibility },
    sprite::Sprite,
    transform::components::{ GlobalTransform, Transform },
    ui::{ widget::ImageNode, IsDefaultUiCamera },
    window::{ PrimaryWindow, Window },
};
use coh_common::line::Line;
use coh_item::components::Gun;
use crate::{ cursor::CrosshairMarker, resources::{ PlayerDirection, PlayerState } };

pub(crate) fn show_item_in_hand(
    player_state: ResMut<PlayerState>,
    mut q_item_in_hand: Query<(&mut Sprite, &mut Transform), With<InHandItemSprite>>,
    item_query: Query<&ImageNode>,
    mut q_windows: Query<&mut Window, With<PrimaryWindow>>,
    q_camera: Query<(&Camera, &GlobalTransform), With<IsDefaultUiCamera>>,
) {
    let (camera, camera_transform) = q_camera.single();
    let window = q_windows.single_mut();
    let Ok((mut sprite, mut transform)) = q_item_in_hand.get_single_mut() else {
        return;
    };
    if let Some(item) = player_state.get_item_in_hands() {
        if let Ok(source_sprite) = item_query.get(item) {
            sprite.image = source_sprite.image.clone();
            sprite.texture_atlas = source_sprite.texture_atlas.clone();
        }
        let cursor = window.cursor_position().unwrap_or_default();

        if let Ok(cursor_world) = camera.viewport_to_world_2d(camera_transform, cursor) {
            let delta = cursor_world - camera_transform.translation().xy();
            let angle = atan2(delta.y, delta.x);
            transform.rotation = Quat::from_rotation_z(angle);
            sprite.flip_y = !(-1.5..=1.5).contains(&angle);
        }
    } else {
        sprite.image = TRANSPARENT_IMAGE_HANDLE;
        sprite.texture_atlas = None;
    }
}

pub(crate) fn aiming(
    q_gun: Query<Entity, (With<Gun>, With<InHandItem>)>,
    mut player_state: ResMut<PlayerState>,
    q_camera: Query<(&Camera, &GlobalTransform), With<IsDefaultUiCamera>>,
    q_line: Query<(&mut Line, &mut Visibility), Without<CrosshairMarker>>,
    mut q_windows: Query<&mut Window, With<PrimaryWindow>>,
    mut crosshair: Query<&mut Visibility, With<CrosshairMarker>>,
    mut q_item_in_hand: Query<&mut Transform, With<InHandItemSprite>>,
) {
    let (camera, camera_transform) = q_camera.single();
    let mut window = q_windows.single_mut();
    let Ok(mut visibility) = crosshair.get_single_mut() else {
        return;
    };
    let Ok(mut transform) = q_item_in_hand.get_single_mut() else {
        return;
    };

    if player_state.has_item_in_hands()
        && !q_gun.is_empty() {
        let cursor = window.cursor_position().unwrap_or_default();
        let cursor_world = camera.viewport_to_world_2d(camera_transform, cursor).unwrap();
        let delta = cursor_world - camera_transform.translation().xy();
        let angle = atan2(delta.y, delta.x);
        draw_line(delta, q_line);
        *visibility = Visibility::Visible;
        window.cursor_options.visible = false;
        transform.translation.z = 1.1;
        match angle {
            angle if (0.0..=PI / 4.0).contains(&angle) || (-PI / 4.0..=0.0).contains(&angle) => {
                player_state.direction = PlayerDirection::Right;
            }
            angle if (PI / 4.0..=(3.0 * PI) / 4.0).contains(&angle) => {
                player_state.direction = PlayerDirection::Forward;
                transform.translation.z = 0.0;
            }
            angle if ((-3.0 * PI) / 4.0..=-PI / 4.0).contains(&angle) => {
                player_state.direction = PlayerDirection::Backward;
            }
            angle if
                ((3.0 * PI) / 4.0..=PI).contains(&angle) ||
                (-PI..=(-3.0 * PI) / 4.0).contains(&angle)
            => {
                player_state.direction = PlayerDirection::Left;
            }
            _ => {
                player_state.direction = PlayerDirection::Right;
            }
        }
    } else {
        *visibility = Visibility::Hidden;
        window.cursor_options.visible = true;
        hidden_line(q_line);
    }
}

fn draw_line(
    cursor: Vec2,
    mut q_line: Query<(&mut Line, &mut Visibility), Without<CrosshairMarker>>
) {
    let points = vec![Vec2::new(0.0, 0.0), cursor];

    let mut line = q_line.single_mut();
    line.0.points = points;
    *line.1 = Visibility::Visible;
}

fn hidden_line(mut q_line: Query<(&mut Line, &mut Visibility), Without<CrosshairMarker>>) {
    let mut line = q_line.single_mut();
    *line.1 = Visibility::Hidden;
}

#[derive(Component)]
pub struct InHandItemSprite;

#[derive(Component)]
pub struct InHandItem;
