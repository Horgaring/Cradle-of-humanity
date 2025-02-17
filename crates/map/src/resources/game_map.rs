use bevy::prelude::*;
use serde::{Serialize, Deserialize};
use anyhow::{Result, Context};
use std::fs::File;
use std::io::{Read, Write};
use crate::components::*;
use crate::noise::PerlinNoise;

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
            max_x = max_x.max(tile.x);
            max_y = max_y.max(tile.y);
        }
        (max_x, max_y)
    }
    pub fn new(size: (u32, u32)) -> Self {
        
        Self {
            version: MAP_VERSION,
            size,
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
    pub fn generate_map(&mut self, noise: &PerlinNoise, scale: f32) {
        for x in 0..self.size.0 {
            for y in 0..self.size.1 {
                let nx = x as f32 * scale / self.size.0 as f32;
                let ny = y as f32 * scale / self.size.1 as f32;

                let mut total = 0.0;
                let mut frequency = 1.0;
                let mut amplitude = 1.0;
                let mut max_value = 0.0;

                for _ in 0..noise.octaves {
                    total += noise.get_value(nx * frequency, ny * frequency) * amplitude;
                    max_value += amplitude;
                    amplitude *= noise.persistence;
                    frequency *= noise.lacunarity;
                }

                // Normalize the result
                total /= max_value;

                
                if total > 0.5 {
                    self.tiles.push(MapTile {
                        x,
                        y,
                        tile_index: 0,
                        layer: 1,
                        flip: 0,
                    })
                }
                else {
                    self.tiles.push(MapTile {
                        x,
                        y,
                        tile_index: 1,
                        layer: 1,
                        flip: 0,
                    })
                }
            }
        }
    }

    pub fn load_from_bin(path: &str) -> Result<Self> {
        let mut file = File::open(path).context("Failed to open map file")?;
        
        // Verify magic number
        let mut magic = [0u8; 4];
        let mut version = [0u8; 4];

        file.read_exact(&mut magic)?;
        let _ = file.read(&mut version)?;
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
