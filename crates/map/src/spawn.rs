use bevy::{
    asset::{ AssetServer, Handle }, ecs::{entity::Entity, query::With, system::{Query, ResMut, Resource}}, hierarchy::{BuildChildren, DespawnRecursiveExt}, log::info, math::{IVec2, UVec2, Vec2, Vec3, Vec3Swizzles, Quat}, prelude::{ Commands, Image, Res }, transform::components::Transform, utils::HashSet
};
use bevy_ecs_tilemap::{
    map::{ TilemapRenderSettings, TilemapTexture, TilemapTileSize },
    prelude::{ TilemapId, TilemapSize },
    tiles::{ TileBundle, TilePos, TileStorage, TileTextureIndex },
    TilemapBundle,
};
use coh_player::Player;
use avian2d::prelude::{Collider, RigidBody};
use crate::{chunk::{Chunk, CHUNK_SIZE}, map_metadata::MapMetadata, noise::PerlinNoise};


// Press WASD to move the camera around, and watch as chunks spawn/despawn in response.

const TILE_SIZE: TilemapTileSize = TilemapTileSize { x: 32.0, y: 32.0 };
// For this example, don't choose too large a chunk size.
// Render chunk sizes are set to 4 render chunks per user specified chunk.
const RENDER_CHUNK_SIZE: UVec2 = UVec2 {
    x: CHUNK_SIZE * 2,
    y: CHUNK_SIZE * 2,
};

const RANGE_OF_RENDER_CHUNKS: i32 = 5;
const RANGE_OF_DESPAWN_CHUNKS: i32 = 10;

fn spawn_chunk(commands: &mut Commands, asset_server: &AssetServer, chunk_pos: IVec2, noise: &PerlinNoise, scale: f32) {
    let tilemap_entity = commands.spawn_empty().id();
    let mut tile_storage = TileStorage::empty(TilemapSize { x: CHUNK_SIZE, y: CHUNK_SIZE });
    info!("Spawning chunk at: ({}, {})", chunk_pos.x, chunk_pos.y);
    let mut chunk = Chunk::new(chunk_pos.x as u32, chunk_pos.y as u32);
    chunk.generate(noise, scale);
    for tile in chunk.tiles.iter() {
        let tile_pos = TilePos { x: tile.x, y: tile.y };
        let tile_entity = commands
            .spawn(TileBundle {
                position: tile_pos,
                tilemap_id: TilemapId(tilemap_entity),
                texture_index: TileTextureIndex(tile.tile_index),
                ..Default::default()
            })
            .id();
        commands.entity(tilemap_entity).add_child(tile_entity);
        tile_storage.set(&tile_pos, tile_entity);
    }
    let transform = Transform::from_translation(Vec3::new(
        chunk_pos.x as f32 * CHUNK_SIZE as f32 * TILE_SIZE.x,
        chunk_pos.y as f32 * CHUNK_SIZE as f32 * TILE_SIZE.y,
        -0.1,
    ));
    let texture_handle: Handle<Image> = asset_server.load("../assets/Grass-Spritesheet(1).png");
    commands.entity(tilemap_entity).insert(TilemapBundle {
        grid_size: TILE_SIZE.into(),
        size: TilemapSize { x: CHUNK_SIZE, y: CHUNK_SIZE },
        storage: tile_storage,
        texture: TilemapTexture::Single(texture_handle),
        tile_size: TILE_SIZE,
        transform,
        render_settings: TilemapRenderSettings {
            render_chunk_size: RENDER_CHUNK_SIZE,
            ..Default::default()
        },
        ..Default::default()
    });
}

fn player_pos_to_chunk_pos(player_pos: &Vec2) -> IVec2 {
    let player_pos = player_pos.as_ivec2();
    let chunk_size: IVec2 = IVec2::new(CHUNK_SIZE as i32, CHUNK_SIZE as i32);
    let tile_size: IVec2 = IVec2::new(TILE_SIZE.x as i32, TILE_SIZE.y as i32);
    player_pos / (chunk_size * tile_size)
}

pub fn spawn_chunks_around_camera(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    player_query: Query<&Transform, With<Player>>,
    noise: Res<PerlinNoise>,
    mut chunk_manager: ResMut<ChunkManager>,
    map_metadata: Res<MapMetadata>,
) {
    for transform in player_query.iter() {
        let player_chunk_pos = player_pos_to_chunk_pos(&transform.translation.xy());
        for y in (player_chunk_pos.y - RANGE_OF_RENDER_CHUNKS)..(player_chunk_pos.y + RANGE_OF_RENDER_CHUNKS) {
            for x in (player_chunk_pos.x - RANGE_OF_RENDER_CHUNKS)..(player_chunk_pos.x + RANGE_OF_RENDER_CHUNKS) {  
                if x < 0 || y < 0 
                || x >= map_metadata.size.x as i32 || y >= map_metadata.size.y as i32 {
                    continue;
                }
                if !chunk_manager.spawned_chunks.contains(&IVec2::new(x, y)) {
                    
                    chunk_manager.spawned_chunks.insert(IVec2::new(x, y));
                    spawn_chunk(&mut commands, &asset_server, IVec2::new(x, y), &noise, 8.0);
                }    
            }
        }
    }
}

pub fn despawn_outofrange_chunks(
    mut commands: Commands,
    camera_query: Query<&Transform, With<Player>>,
    chunks_query: Query<(Entity, &Transform), With<TileStorage>>,
    mut chunk_manager: ResMut<ChunkManager>,
) {
    for camera_transform in camera_query.iter() {
        for (entity, chunk_transform) in chunks_query.iter() {
            let chunk_pos = chunk_transform.translation.xy();
            let distance = camera_transform.translation.xy().distance(chunk_pos);
            if distance > CHUNK_SIZE as f32 * TILE_SIZE.x * RANGE_OF_DESPAWN_CHUNKS as f32 {
                let x = (chunk_pos.x / (CHUNK_SIZE as f32 * TILE_SIZE.x)).floor() as i32;
                let y = (chunk_pos.y / (CHUNK_SIZE as f32 * TILE_SIZE.y)).floor() as i32;
                chunk_manager.spawned_chunks.remove(&IVec2::new(x, y));
                commands.entity(entity).despawn_recursive();
            }
        }
    }
}

pub fn spawn_border_walls(
    mut commands: Commands,
    map_metadata: Res<MapMetadata>,
) {
    // Размеры карты в пикселях
    let chunk_pixel_size_x = CHUNK_SIZE as f32 * TILE_SIZE.x;
    let chunk_pixel_size_y = CHUNK_SIZE as f32 * TILE_SIZE.y;
    let map_width_px = map_metadata.size.x as f32 * chunk_pixel_size_x;
    let map_height_px = map_metadata.size.y as f32 * chunk_pixel_size_y;

    // Толщина стены (радиус капсулы)
    let wall_radius = 0.5; // толщина ~ один тайл

    // Горизонтальные стены (сверху и снизу), капсула по умолчанию вертикальная — поворачиваем на 90°
    let horizontal_length = map_width_px;
    let horizontal_rot = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);

    // Нижняя стена, чуть ниже нуля, чтобы не пересекать видимые тайлы
    commands.spawn((
        RigidBody::Static,
        Collider::capsule(wall_radius, horizontal_length),
        Transform::from_xyz(map_width_px * 0.5 - TILE_SIZE.x * 0.5, -wall_radius - TILE_SIZE.y * 0.5, 0.0).with_rotation(horizontal_rot),
    ));

    // Верхняя стена, чуть выше верхней границы
    commands.spawn((
        RigidBody::Static,
        Collider::capsule(wall_radius, horizontal_length),
        Transform::from_xyz(map_width_px * 0.5 - TILE_SIZE.x * 0.5, map_height_px + wall_radius - TILE_SIZE.y * 0.5, 0.0).with_rotation(horizontal_rot),
    ));

    // Вертикальные стены (слева и справа), капсула вертикальная — без поворота
    let vertical_length = map_height_px;

    // Левая стена, чуть левее нуля
    commands.spawn((
        RigidBody::Static,
        Collider::capsule(wall_radius, vertical_length),
        Transform::from_xyz(-wall_radius - TILE_SIZE.x * 0.5, map_height_px * 0.5 - TILE_SIZE.y * 0.5, 0.0),
    ));

    // Правая стена, чуть правее правой границы
    commands.spawn((
        RigidBody::Static,
        Collider::capsule(wall_radius, vertical_length),
        Transform::from_xyz(map_width_px + wall_radius - TILE_SIZE.x * 0.5, map_height_px * 0.5 - TILE_SIZE.y * 0.5, 0.0),
    ));
}

#[derive(Default, Debug, Resource)]
pub struct ChunkManager {
    pub spawned_chunks: HashSet<IVec2>,
}
