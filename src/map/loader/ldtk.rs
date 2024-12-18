use std::fs;

use bevy::prelude::*;
use ldtk_rust::Project;
use crate::map::{components::MapTile, resources::GameMap};
use anyhow::{Context, Result};
use serde_json;

pub fn load_map(path: &str) -> Result<GameMap> {
    
    let project: Project = Project::new(path);
    
    let mut game_map = GameMap::new();
    
    // Process each level in the project
    for level in project.levels {
        // Extract tiles from layers
        if let Some(layer_instances) = level.layer_instances {
            for layer_instance in layer_instances {
                for tile in &layer_instance.grid_tiles {
                    game_map.tiles.push(MapTile {
                        x: tile.px[0] as u32,
                        y: tile.px[1] as u32,
                        layer: 0,
                        tile_index: tile.t as u32,
                        flip: tile.f,
                        // Add other tile properties as needed
                    });
                }
            }
        }
    }
    
    Ok(game_map)
}


fn load_map_system(mut commands: Commands) {
    // TODO: Make the path configurable
    let path = "/home/dima/Desktop/StalkerLike.ldtk";
    match load_map(path) {
        Ok(game_map) => {
            commands.insert_resource(game_map);
            info!("LDTK map loaded successfully");
        }
        Err(e) => {
            error!("Failed to load LDTK map: {}", e);
        }
    }
}