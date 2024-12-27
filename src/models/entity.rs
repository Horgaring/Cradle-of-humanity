use bevy::{ecs::system::EntityCommand, prelude::*};

pub struct Entity {
    name: String,
    strength: i32,
    max_strength: i32,
}
#[derive(Component,Clone, Copy)]
pub struct Cell {
    pub id: bevy::prelude::Entity,

    pub x: usize,
    pub y: usize,
    pub entity: Option<EntityCell>,
    pub is_free: bool,
}
#[derive(Component,Clone, Copy)]
pub struct EntityCell {
    pub id: bevy::prelude::Entity,
}
