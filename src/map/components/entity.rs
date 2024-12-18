use bevy::prelude::*;
use serde::{Serialize, Deserialize};

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct MapEntity {
    pub entity_type: String,
    pub x: f32,
    pub y: f32,
    pub properties: Vec<(String, String)>,
}

impl MapEntity {
    pub fn transform(&self) -> Transform {
        Transform::from_xyz(self.x, self.y, 1.0)
    }
}
