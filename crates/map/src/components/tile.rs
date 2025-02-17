use bevy::prelude::*;
use serde::{Serialize, Deserialize};

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct MapTile {
    pub x: u32,
    pub y: u32,
    pub tile_index: u32,
    pub flip: i64,
    pub layer: u32,
}


