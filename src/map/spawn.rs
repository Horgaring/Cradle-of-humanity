use bevy::{asset::{AssetServer, Handle}, core::Name, prelude::{Commands, Image, InheritedVisibility, Res, Transform, ViewVisibility, Visibility}, render::view::RenderLayers, utils::default};
use bevy_ecs_tilemap::{map::{TilemapGridSize, TilemapId, TilemapRenderSettings, TilemapSize, TilemapTexture, TilemapTileSize, TilemapType}, prelude::get_tilemap_center_transform, tiles::{TileBundle, TileFlip, TilePos, TileStorage, TileTextureIndex, TileVisible}, FrustumCulling, TilemapBundle};

pub fn spawn(
    mut commands: Commands,
    texture_handle: Handle<Image>,
    game_map: &super::resources::GameMap,
) {
    let tilemap_entity = commands.spawn_empty().id();
    let map_size = TilemapSize::new(game_map.size.0, game_map.size.1);
    let mut tile_storage = TileStorage::empty(map_size);
    for tile in game_map.tiles.iter() {
        let tile_pos = TilePos { x: tile.x as u32, y: tile.y as u32 };
        let tile_entity = commands
            .spawn((TileBundle {
                position: tile_pos,
                tilemap_id: TilemapId(tilemap_entity),
                texture_index: TileTextureIndex(tile.tile_index),
                ..default()
            }
            ))
                .id();
            tile_storage.set(&tile_pos, tile_entity);
        }
    
    let tile_size = TilemapTileSize { x: 32.0, y: 32.0 };  // Match the actual texture size
    let grid_size = tile_size.into();
    let map_type = TilemapType::Square;  // Explicitly set square type for the tilemap
    
    commands.entity(tilemap_entity).insert(TilemapBundle {
        grid_size,
        map_type,
        size: map_size,
        storage: tile_storage,
        texture: TilemapTexture::Single(texture_handle),
        tile_size,
        transform: get_tilemap_center_transform(&map_size, &grid_size, &map_type, 0.0),
        ..default()
    });

    // Add atlas to array texture loader so it's preprocessed before we need to use it.
    // Only used when the atlas feature is off and we are using array textures.
    #[cfg(all(not(feature = "atlas"), feature = "render"))]
    {
        array_texture_loader.add(TilemapArrayTexture {
            texture: TilemapTexture::Single(asset_server.load("tiles.png")),
            tile_size,
            ..Default::default()
        });
    }
}