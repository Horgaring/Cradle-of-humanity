use std::fs;
use bevy::prelude::{KeyCode, Resource};
use serde::{ Deserialize, Serialize};


#[derive(Debug, Serialize, Deserialize, Resource)]
pub struct KeyBoardConfig {
    pub forward: KeyCode,
    pub backward: KeyCode,
    pub left: KeyCode,
    pub right: KeyCode,
    pub jump: KeyCode,
    pub open_inventory: KeyCode,
    pub rotate_icon: KeyCode,
}

impl Default for KeyBoardConfig {
    fn default() -> Self {
        Self {
            forward: KeyCode::KeyW,
            backward: KeyCode::KeyS,
            left: KeyCode::KeyA,
            right: KeyCode::KeyD,
            jump: KeyCode::Space,
            open_inventory: KeyCode::KeyI,
            rotate_icon: KeyCode::KeyR,
        }
    }
}

impl KeyBoardConfig {
    pub fn load_from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let contents = fs::read_to_string(path)?;
        let config: KeyBoardConfig = serde_json::from_str(&contents)?;
        Ok(config)
    }

    pub fn save_to_file(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }

    pub fn generate_default(path: &str) -> Self {
        let config = Self::default();
        config.save_to_file(path).unwrap();
        config
    }
}
