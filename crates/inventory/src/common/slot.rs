use bevy::ecs::component::Component;

#[derive(Component,Clone, Copy)]
pub struct Slot {
    pub id: bevy::prelude::Entity,
    pub inventory: bevy::prelude::Entity,
    pub x: i32,
    pub y: i32,
    pub item: Option<bevy::prelude::Entity>,
    pub is_free: bool,
}
#[derive(Component,Clone, Copy)]
pub struct ItemSlot;