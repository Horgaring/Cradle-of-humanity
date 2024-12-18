use bevy::prelude::*;
use serde::{Serialize, Deserialize};

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct MapStructure {
    pub structure_type: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub properties: Vec<(String, String)>,
}

impl MapStructure {
    pub fn transform(&self) -> Transform {
        Transform::from_xyz(self.x as f32, self.y as f32, 0.5)
    }
}
