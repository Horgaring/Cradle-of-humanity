use bevy::{
    asset::Handle,
    color::Color,
    image::Image,
    prelude::{ Bundle, ImageNode, Transform },
    sprite::TextureAtlas,
    ui::{ widget::NodeImageMode, BackgroundColor, GlobalZIndex, Node, PositionType, Val },
    utils::default,
};
use crate::common::slot::ItemSlot;

#[derive(Bundle)]
pub struct ItemSlotBundle {
    slot: ItemSlot,
    node: Node,
    transform: Transform,
    background_color: BackgroundColor,
    imagenode: ImageNode,
    z_index: GlobalZIndex,
}

impl ItemSlotBundle {
    pub fn new(
        width: i32,
        height: i32,
        texture: Handle<Image>,
        texture_atlas: Option<TextureAtlas>,
        cell_size: f32
    ) -> Self {
        Self {
            slot: ItemSlot,
            node: Node {
                width: Val::Px((width as f32) * cell_size),
                height: Val::Px((height as f32) * cell_size),
                position_type: PositionType::Absolute,
                ..default()
            },
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
            background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
            imagenode: ImageNode {
                image: texture,
                texture_atlas,
                image_mode: NodeImageMode::Stretch,
                ..default()
            },
            z_index: GlobalZIndex(10),
        }
    }
}
