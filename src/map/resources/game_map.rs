use bevy::prelude::*;
use serde::{Serialize, Deserialize};
use anyhow::{Result, Context};
use std::fs::File;
use std::io::{Read, Write};
use crate::map::components::*;

pub const MAP_VERSION: f32 = 0.1;
pub const MAP_MAGIC: [u8; 4] = *b"TIUM"; // Time ISS Up Map
pub const SUPPORTED_VERSION: [f32; 1] = [0.1];

#[derive(Resource, Debug, Clone, Serialize, Deserialize, Default)]
pub struct GameMap {
    pub version: f32,
    pub size: (u32, u32),
    pub tiles: Vec<MapTile>,
    pub entities: Vec<MapEntity>,
    pub structures: Vec<MapStructure>,
}

impl GameMap {
    pub fn get_size(&self) -> (u32, u32) {
        let mut max_x = 0;
        let mut max_y = 0;
        for tile in &self.tiles {
            max_x = max_x.max(tile.x as u32);
            max_y = max_y.max(tile.y as u32);
        }
        (max_x, max_y)
    }
    pub fn new() -> Self {
        Self {
            version: MAP_VERSION,
            size: (0, 0),
            tiles: Vec::new(),
            entities: Vec::new(),
            structures: Vec::new(),
        }
    }

    pub fn save_to_bin(&self, path: &str) -> Result<()> {
        let mut file = File::create(path).context("Failed to create map file")?;
        
        // Write magic number
        file.write_all(&MAP_MAGIC)?;
        
        // Serialize the map data
        let serialized = bincode::serialize(&self)?;
        file.write_all(&serialized)?;
        
        Ok(())
    }

    pub fn load_from_bin(path: &str) -> Result<Self> {
        let mut file = File::open(path).context("Failed to open map file")?;
        
        // Verify magic number
        let mut magic = [0u8; 4];
        let mut version = [0u8; 4];

        file.read_exact(&mut magic)?;
        file.read(&mut version,)?;
        if !SUPPORTED_VERSION.contains(&f32::from_le_bytes(version)) {
            return Err(anyhow::anyhow!("Unsupported map version"));
            
        }
        if magic != MAP_MAGIC {
            return Err(anyhow::anyhow!("Invalid map file format"));
        }
        
        // Read and deserialize the rest of the data
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)?;
        let map: GameMap = bincode::deserialize(&buffer)?;
        
        Ok(map)
    }
}
