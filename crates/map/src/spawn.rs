use bevy::{asset::{AssetServer, Handle}, core::Name, math::{UVec2, Vec2}, prelude::{Commands, Image, InheritedVisibility, Res, Transform, ViewVisibility, Visibility}, render::view::RenderLayers, sprite::{Sprite, TextureAtlas, TextureAtlasLayout}, utils::default};

pub fn spawn_map(
    mut commands: Commands,
    texture_handle: Handle<Image>,
    game_map: &super::resources::GameMap,
    textures: Res<AssetServer>,
) {
    let texture_atlas_handle = textures.add(TextureAtlasLayout::from_grid(UVec2::new(32,32), 2, 1, None, None));
    for tile in &game_map.tiles {
        commands.spawn((
            Sprite {
                custom_size: Some(Vec2::new(32.0, 32.0)),
                image: texture_handle.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: texture_atlas_handle.clone(),
                    index: tile.tile_index as usize,
                }),
                ..default()
            },
            Transform::from_xyz(tile.x as f32 * 32.0, tile.y as f32 * 32.0, 0.0),
        ));
    }
}
