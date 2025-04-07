use bevy::ecs::system::Resource;
use bevy::math::{UVec2, Vec2};
use serde::{Serialize, Deserialize};
use anyhow::{anyhow, Context, Result};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

const MAP_VERSION: f32 = 0.1;
const MAP_MAGIC: [u8; 4] = *b"TIUM"; // Time ISS Up Map
const SUPPORTED_VERSION: [f32; 1] = [0.1];
const MAP_FILE_PATH: &str = "map_metadata.bin";

#[derive(Debug, Clone, Serialize, Deserialize, Default,Resource)]
pub struct MapMetadata {
    pub version: f32,
    pub size: UVec2,
    pub name: String,
}

impl MapMetadata {
    
    pub fn new(size: (u32, u32), name: String) -> Self {
        Self {
            version: MAP_VERSION,
            size: UVec2::new(size.0, size.1),
            name,
        }
    }

    pub fn save_to_bin(&self, dir: &str) -> Result<()> {
        let path = Path::new(&dir);
        if !path.is_dir() {
            return Err(anyhow!("Path is not a directory"));
        }
        let mut file = File::create(path.with_file_name(MAP_FILE_PATH)).context("Failed to create map file")?;
        
        // Write magic number
        file.write_all(&MAP_MAGIC)?;
        
        // Serialize the map data
        let serialized = bincode::serialize(&self)?;
        file.write_all(&serialized)?;
        
        Ok(())
    }

    pub fn load_from_bin(path: &str) -> Result<Self> {
        let mut file = File::open(format!("{}/{}", path, MAP_FILE_PATH)).context("Failed to open map file")?;
        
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
        
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)?;
        let map: MapMetadata = bincode::deserialize(&buffer)?;
        
        Ok(map)
    }

    
}
