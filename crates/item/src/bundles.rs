use bevy::{color, prelude::*};
use avian2d::prelude::{AngularDamping, AngularVelocity, Collider, LinearDamping, LinearVelocity, RigidBody, Sensor};

use crate::models::entity::Item;

#[derive(Bundle)]
pub struct ItemBundle{
    pub physics_bundle: PhysicsBundle,
    pub item: Item
}

#[derive(Bundle)]
pub struct PhysicsBundle {
    pub sprite: Sprite,
    pub rigid_body: RigidBody,
    pub linear_velocity: LinearVelocity,
    pub angular_velocity: AngularVelocity,
    pub linear_damping: LinearDamping,
    pub angular_damping: AngularDamping,
    pub collider: Collider,
    pub transform: Transform,
    pub global_transform: GlobalTransform,
    pub visibility: Visibility,
    pub inherited_visibility: InheritedVisibility,
    pub view_visibility: ViewVisibility,
    pub background_color: BackgroundColor,
}

impl Default for PhysicsBundle {
    fn default() -> Self {
        Self {
            sprite: Sprite::default(),
            rigid_body: RigidBody::Dynamic,
            linear_velocity: LinearVelocity::ZERO,
            angular_velocity: AngularVelocity::ZERO,
            linear_damping: LinearDamping(1.0),
            angular_damping: AngularDamping(1.0),
            collider: Collider::capsule(10.0, 10.0),
            transform: Transform::default(),
            global_transform: GlobalTransform::default(),
            visibility: Visibility::default(),
            inherited_visibility: InheritedVisibility::default(),
            view_visibility: ViewVisibility::default(),
            background_color: color::Color::linear_rgba(0.0, 0.0, 0.0, 1.).into(),
        }
    }
}

#[derive(Bundle)]
pub struct SensorBundle {
    pub transform: Transform,
    pub global_transform: GlobalTransform,
    pub trigger: Sensor,
    pub sensor_collider: Collider,
}

impl Default for SensorBundle {
    fn default() -> Self {
        Self {
            transform: Transform::default(),
            global_transform: GlobalTransform::default(),
            trigger: Sensor,
            sensor_collider: Collider::circle(100.0),
        }
    }
}
