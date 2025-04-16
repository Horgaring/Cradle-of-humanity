use std::f32::consts::PI;

use avian2d::prelude::Collider;
use bevy::{
    asset::AssetServer, ecs::{
        entity::Entity, query::With, system::{Commands, Query, Res}
    }, input::{mouse::MouseButton, ButtonInput}, math::{EulerRot, Quat, UVec2, Vec2, Vec3}, sprite::{Sprite, TextureAtlas, TextureAtlasLayout}, time::Time, transform::components::{GlobalTransform, Transform}, utils::default
};
use coh_common::{InHandItem, InHandItemSprite};

use crate::components::Gun;

use super::bullet::*;

pub fn fire(
    q_item_in_hand_sprite: Query<&GlobalTransform, With<InHandItemSprite>>,
    q_item_in_hand: Query<&Gun, With<InHandItem>>,
    mut commands: Commands,
    textures: Res<AssetServer>,
    mouse_btn: Res<ButtonInput<MouseButton>>
) {
    if !mouse_btn.just_pressed(MouseButton::Left) {
        return;
    }
        let Ok(sprite_transform) = q_item_in_hand_sprite.get_single() else {
            return;
        };

        let Ok(mut _item) = q_item_in_hand.get_single() else {
            return;
        };

        //let item_data = item_manager.get_item_by_id(&item.ammo_id).unwrap();

        let direction = sprite_transform.rotation().to_euler(EulerRot::XYZ);
        let rotation = Quat::from_rotation_z(direction.2 + PI / 2.);

        commands.spawn((
            Bullet {
                direction: Vec2::new(direction.2.cos(), direction.2.sin()),
                speed: 1000.,
                range: 3_000.
            },
            Damage(15.),
            StructureDamage(10.),
            Sprite {
                image: textures.load("./Ammo.png"),
                texture_atlas: Some(TextureAtlas {
                    layout: textures.add(TextureAtlasLayout::from_grid(UVec2::new(16,16), 4, 1, None, None)),
                    index: 3,
                }),
                custom_size: Some(Vec2::new(10.0, 10.0)),
                ..default()
            },
            Collider::circle(1.0),
            Transform::from_translation(sprite_transform.translation())
                .with_rotation(rotation),
            
        ));
    
}

pub fn update_bullet(
    mut q_bullet: Query<(Entity,&mut Transform, &mut Bullet), With<Bullet>>,
    time: Res<Time>,
    mut q_player: Query<&mut GlobalTransform, With<InHandItemSprite>>,
    mut commands: Commands
) {
    for (entity,mut transform, bullet) in q_bullet.iter_mut() {
        let bullet_direction = bullet.direction * bullet.speed * time.delta_secs();
        transform.translation += Vec3::new(bullet_direction.x, bullet_direction.y, 0.);

        let Ok(player_transform) = q_player.get_single_mut() else {
            return;
        };

        if transform.translation.distance(player_transform.translation()) > bullet.range {
            commands.entity(entity).despawn();
        }
    }
}

