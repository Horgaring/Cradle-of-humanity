use bevy::{
    ecs::{ component::Component, entity::Entity, query::{ With, Without }, system::* },
    input::{ keyboard::KeyCode, ButtonInput },
    render::texture::TRANSPARENT_IMAGE_HANDLE,
    transform::components::GlobalTransform,
    ui::widget::ImageNode,
    utils::info,
    window::Window,
};
use coh_item::models::entity::Item;
use coh_player::resources::PlayerState;
use crate::{ container::{ ItemLink, CELL_SIZE }, common::resources::InventoryState };

#[derive(Component, Clone, Copy)]
pub struct Slot {
    pub id: Entity,
    pub inventory: Entity,
    pub x: i32,
    pub y: i32,
    pub item: Option<Entity>,
    pub is_free: bool,
}
#[derive(Component, Clone, Copy)]
pub struct ItemSlot;

#[derive(Component)]
#[require(ImageNode)]
pub struct BindingSlot {
    pub item_slot: Option<Entity>,
    pub key: KeyCode,
}

pub(crate) fn bind_entity(
    windows: Query<&Window>,
    item_links: Query<&ItemLink>,
    mut cells_query: Query<(&mut BindingSlot, &mut GlobalTransform), Without<Item>>,
    inventory_state: ResMut<InventoryState>
) {
    for (mut initial_cell, cell_transform) in cells_query.iter_mut() {
        if item_links.get(inventory_state.active_entity.unwrap()).is_ok() {
            return;
        }
        let x_min = cell_transform.affine().translation.x - CELL_SIZE / 2.0;
        let y_min = cell_transform.affine().translation.y - CELL_SIZE / 2.0;
        let x_max = cell_transform.affine().translation.x + CELL_SIZE / 2.0;
        let y_max = cell_transform.affine().translation.y + CELL_SIZE / 2.0;
        if let Some(cursor_pos) = windows.single().cursor_position() {
            if
                cursor_pos.x >= x_min &&
                cursor_pos.x <= x_max &&
                cursor_pos.y >= y_min &&
                cursor_pos.y <= y_max
            {
                info("binded");
                initial_cell.item_slot = Some(inventory_state.active_entity.unwrap());
            }
        }
    }
}

pub fn update_ico(
    mut cells_query: Query<(&mut BindingSlot, &mut ImageNode), Without<Item>>,
    image_query: Query<&ImageNode, With<Item>>
) {
    for (mut slot, mut cell_image) in cells_query.iter_mut() {
        if slot.item_slot.is_some() {
            if let Ok(image_node) = image_query.get(slot.item_slot.unwrap()) {
                cell_image.image = image_node.image.clone();
                cell_image.texture_atlas = image_node.texture_atlas.clone();
            } else {
                slot.item_slot = None;
            }
        } else {
            cell_image.image = TRANSPARENT_IMAGE_HANDLE;
        }
    }
}

pub fn activate_bind_slot(
    cells_query: Query<&BindingSlot>,
    input: Res<ButtonInput<KeyCode>>,
    mut player_state: ResMut<PlayerState>,
    mut commands: Commands
) {
    for bind_slot in cells_query.iter() {
        if input.just_pressed(bind_slot.key) {
            if bind_slot.item_slot.is_some()
                && player_state.get_item_in_hands() != bind_slot.item_slot {
                player_state.set_item_in_hands(Some(bind_slot.item_slot.unwrap()), &mut commands);
            }
            else {
                player_state.set_item_in_hands(None, &mut commands);
            }
        }
    }
}
