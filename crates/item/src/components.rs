use bevy::prelude::Component;
use serde::Deserialize;

#[derive(Debug, Clone, Component, Deserialize)]
pub struct Gun {
    pub ammo_id: String,
}

#[derive(Debug, Clone, Component, Deserialize)]
pub struct Ammo {
    pub damage: f32,
}

#[derive(Debug, Clone, Component, Deserialize)]
pub enum ItemAttribute {
    Gun(Gun),
    Ammo(Ammo),
    
}