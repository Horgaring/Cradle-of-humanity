use std::{ collections::HashMap, fs, io::BufReader };

use bevy::{
    asset::AssetServer, ecs::{entity::Entity, system::Res}, image::Image, math::{ UVec2, Vec2 }, prelude::{ Commands, EntityCommands, Resource }, sprite::{ Sprite, TextureAtlas, TextureAtlasLayout }, transform::components::Transform, utils::default
};
use serde::{ Deserialize, Serialize };
use anyhow::Result;

use crate::{ bundles::ItemBuilder, models::entity::{ IconInfo, Item, Rotate } };

use super::components::ItemAttribute;

macro_rules! insert_attribute_types {
    ($entity:ident, $component:ident, [$($attr_type:ident),* $(,)?]) => {
        $(
            if let ItemAttribute::$attr_type(attr) = $component {
                $entity.insert(attr.clone());
            }
        )*
    };
}

#[derive(Resource)]
pub struct ItemManager {
    pub items: HashMap<String, ItemData>,
}

impl ItemManager {
    pub fn get_item_by_id(&self, id: &str) -> Result<&ItemData, Box<dyn std::error::Error>> {
        if let Some(item) = self.items.get_key_value(id) {
            Ok(item.1)
        } else {
            Err("Item not found".into())
        }
    }

    pub fn load_items(folder_path: &str) -> Result<ItemManager> {
        if fs::metadata(folder_path).is_err() {
            return Err(anyhow::anyhow!("Folder not found"));
        }
        let mut item_manager = ItemManager {
            items: HashMap::new(),
        };
        for entry in fs::read_dir(folder_path)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() || path.extension().unwrap() != "json" {
                continue;
            }
            let file = fs::File::open(&path)?;
            let reader = BufReader::new(file);
            let items: Vec<ItemData> = serde_json::from_reader(reader)?;
            for item_data in items {
                item_manager.items.insert(item_data.id.clone(), item_data);
            }
        }
        Ok(item_manager)
    }

    pub fn spawn_item(item_data: &ItemData, mut command: Commands) {
        let mut item = command.spawn(item_data.get_item());
        for component in &item_data.components {
            insert_attribute_types!(item, component, [Gun, Ammo]);
        }
    }

    pub fn insert_item_into_entity(item_data: &ItemData, mut command: EntityCommands<'_>) {
        command.insert(item_data.get_item());
        for component in &item_data.components {
            insert_attribute_types!(command, component, [Gun, Ammo]);
        }
    }
}

#[derive(Deserialize)]
pub struct ItemData {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon_path: String,
    pub icon_x: i32,
    pub icon_y: i32,
    pub sprite_info: SpriteInfo,
    pub components: Vec<ItemAttribute>,
}

impl ItemData {
    pub fn get_item(&self) -> Item {
        Item {
            icon_info: IconInfo { x: self.icon_x, y: self.icon_y, rotation: Rotate::Right },
            name: self.name.to_string(),
            description: self.description.to_string(),
            id: self.id.to_string(),
        }
    }
    pub fn get_atlas_layout(&self) -> TextureAtlasLayout {
        TextureAtlasLayout::from_grid(
            self.sprite_info.size,
            self.sprite_info.y,
            self.sprite_info.x,
            None,
            None
        )
    }
    pub fn get_index(&self) -> usize {
        (self.sprite_info.x * self.sprite_info.y - 1) as usize
    }
}
#[derive(Serialize, Deserialize)]
pub struct SpriteInfo {
    pub size: UVec2,
    pub x: u32,
    pub y: u32,
}

pub fn spawn_item(item_data: &ItemData, commands: &mut Commands, textures: &Res<AssetServer>, transform: Transform) -> Entity {
    let handle = textures.load::<Image>(item_data.icon_path.to_string());
    let item_entity = ItemBuilder::new(item_data.get_item())
        .with_sprite(Sprite {
            image: handle,
            texture_atlas: Some(TextureAtlas {
                layout: textures.add(item_data.get_atlas_layout()),
                index: item_data.get_index(),
            }),
            custom_size: Some(Vec2::new(30.0, 30.0)),
            ..default()
        })
        .with_transform(transform)
        .spawn(commands);

    ItemManager::insert_item_into_entity(item_data, commands.entity(item_entity));

    item_entity
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_itemdata() {
        let json =
            r#"
        [
            {
        "id": "glock_17",
        "name": "Glock 17",
        "description": "this is a glock",
        "icon_path": "./pistols.png",
        "icon_x": 2,
        "icon_y": 2,
        "sprite_info": {
            "size": [32, 32],
            "x": 2,
            "y": 1
        },
        "components": [
            {
                "Gun": {
                    "ammo_id": "9mm"
                }
            }
        ]
    }
        ]
        "#;

        let data: Vec<ItemData> = serde_json::from_str(json).expect("Failed to parse JSON");
        assert_eq!(data.len(), 1);
        let item = &data[0];
        assert_eq!(item.id, "glock_17");
        assert_eq!(item.name, "Glock 17");
        assert_eq!(item.description, "this is a glock");
        assert_eq!(item.icon_path, "./pistols.png");

        let gun = match &item.components[0] {
            ItemAttribute::Gun(gun) => gun,
            _ => panic!("Expected Gun"),
        };
        assert_eq!(gun.ammo_id, "9mm");
    }
}
