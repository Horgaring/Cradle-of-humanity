use bevy::{color, prelude::*};
use avian2d::prelude::{AngularDamping, AngularVelocity, Collider, LinearDamping, LinearVelocity, RigidBody, Sensor};

use crate::models::entity::Item;

pub struct ItemBuilder{
    pub item_bundle: Option<ItemBundle>,
    pub sensor_bundle: Option<SensorBundle>,
    pub item: Item
}
impl ItemBuilder{
    pub fn new(item: Item) -> Self{
        Self{
            item_bundle: Some(ItemBundle::default()),
            item,
            sensor_bundle: Some(SensorBundle::default())
        }
    }
    pub fn with_item_bundle(&mut self, extend: impl Fn(ItemBundle) -> ItemBundle) -> &mut Self {
        self.item_bundle = extend(self.item_bundle.take().unwrap()).into();
        self
    }
    pub fn with_sensor_bundle(&mut self, extend: impl Fn(SensorBundle) -> SensorBundle) -> &mut Self {
        self.sensor_bundle = extend(self.sensor_bundle.take().unwrap()).into();
        self
    }
    pub fn with_transform(&mut self, transform: Transform) -> &mut Self {
        self.item_bundle.as_mut().unwrap().transform = transform;
        self
    }
    pub fn with_sprite(&mut self, sprite: Sprite) -> &mut Self {
        self.item_bundle.as_mut().unwrap().sprite = sprite;
        self
    }
    pub fn spawn(&mut self, commands: &mut Commands) -> Entity {
        let item = self.item.clone();
        let sensor = self.sensor_bundle.take().unwrap();
        let item_bundle = self.item_bundle.take().unwrap();
        commands.spawn((
            item,
            item_bundle,
        )).with_children(|parent|{
            parent.spawn(sensor);
        }).id()
    }
}

#[derive(Bundle)]
pub struct ItemBundle {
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

impl Default for ItemBundle {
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
