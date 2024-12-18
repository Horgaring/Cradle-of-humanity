use bevy::prelude::*;
use bevy_ecs_tilemap::prelude::*;
use serde::{Serialize, Deserialize};

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct MapTile {
    pub x: u32,
    pub y: u32,
    pub tile_index: u32,
    pub flip: i64,
    pub layer: u32,
}

impl MapTile {
    pub fn to_tile_pos(&self) -> TilePos {
        TilePos { x: self.x as u32, y: self.y as u32 }
    }
}
