use bevy::utils::info;

use crate::{noise::PerlinNoise, tile::MapTile};

pub const CHUNK_SIZE: u32 = 16;

pub struct Chunk {
    pub x: u32,
    pub y: u32,
    pub tiles: Vec<MapTile>,
}

impl Chunk {
    pub fn new(x: u32, y: u32) -> Self {
        Self {
            x,
            y,
            tiles: Vec::new(),
        }
    }

    pub fn generate(&mut self, noise: &PerlinNoise, scale: f32) {
        for x in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                let nx = (x + (self.x * CHUNK_SIZE)) as f32 * scale / 1000 as f32;
                let ny = (y + (self.y * CHUNK_SIZE)) as f32 * scale / 1000 as f32;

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
}