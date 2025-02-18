use bevy::{asset::Handle, color::Color, image::Image, prelude::{Bundle, Entity, Event}, sprite::TextureAtlas, ui::BackgroundColor};
use coh_item::models::entity::{IconInfo, Item};
use super::{bundles::ItemSlotBundle, container::{ItemLink, CELL_SIZE}};

#[derive(Event)]
pub struct PlaceItemToCellEvent {
    pub parent_cell: Entity,
    pub entity: Entity,
}
#[derive(Event)]
pub struct RemoveEntityFromInvEvent {
    pub check:  Box<dyn Fn(Entity) -> bool + Send + Sync>,
    pub inventory: Entity,
}
/// Event to add an entity to the inventory
#[derive(Event)]
pub struct AddEntityToInvEvent{
    pub inventory: Entity,
    pub item: Item,
    pub texture: Handle<Image>,
    pub texture_atlas: Option<TextureAtlas>
}
/// Event to add an entity to the environment inventory
#[derive(Event)]
pub struct AddEntityToEnvInvEvent{
    pub inventory: Entity,
    pub item: Item,
    pub parent_item: Entity,
    pub texture: Handle<Image>,
    pub texture_atlas: Option<TextureAtlas>
}

/// Trait for events that add items to an inventory
pub trait InventoryAddEvent: Event {
    fn get_inventory(&self) -> Entity;
    fn get_item(&self) -> Item;
    fn create_bundle(&self) -> impl Bundle;
}

impl InventoryAddEvent for AddEntityToInvEvent {
    fn get_inventory(&self) -> Entity {
        self.inventory
    }
    fn get_item(&self) -> Item {
        self.item.clone()
    }
    fn create_bundle(&self) -> impl Bundle {
        let IconInfo { x, y, .. } = self.item.icon_info;
        (
            ItemSlotBundle::new(x as i32, y as i32, self.texture.clone(), self.texture_atlas.clone(), CELL_SIZE),
            self.item.clone(),

        )
    }
}

impl InventoryAddEvent for AddEntityToEnvInvEvent {
    fn get_inventory(&self) -> Entity {
        self.inventory
    }
    fn get_item(&self) -> Item {
        self.item.clone()
    }
    fn create_bundle(&self) -> impl Bundle {
        let IconInfo { x, y, .. } = self.item.icon_info;
        (
            ItemSlotBundle::new(x as i32, y as i32, self.texture.clone(), self.texture_atlas.clone(), CELL_SIZE),
            self.item.clone(),
            ItemLink{parent: self.parent_item},
        )
    }
}