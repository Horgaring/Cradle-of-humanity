use bevy::app::{Plugin, Update};
use manager::ItemManager;
use tools::weapon::gun::{fire, update_bullet};

pub mod bundles;
pub mod models;
pub mod manager;
pub mod components;
pub mod tools;
pub mod debug;

pub struct ItemPlugin;

impl Plugin for ItemPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app
            .insert_resource(ItemManager::load_items("./data/items").unwrap())
            .add_systems(Update, (fire,update_bullet));
    }
}