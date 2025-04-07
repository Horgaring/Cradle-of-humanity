use bevy::{app::{App, Plugin, Startup, Update}, ecs::system::Commands};
use bevy_ecs_tilemap::TilemapPlugin;
use map_metadata::MapMetadata;
use noise::PerlinNoise;
use spawn::{despawn_outofrange_chunks, spawn_chunks_around_camera, ChunkManager};

pub mod noise;
pub mod spawn;
pub mod map_metadata;
pub mod chunk;
pub mod test_noise;
pub mod tile;

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(TilemapPlugin)
        .insert_resource(ChunkManager::default())
        .insert_resource(MapMetadata::default())
        .add_systems(Update, ( spawn_chunks_around_camera,despawn_outofrange_chunks))
        .add_systems(Startup,create_map);
    }
}

pub fn create_map(
    mut commands: Commands,
) {
    commands.insert_resource(PerlinNoise::new(6000));
    commands.insert_resource(MapMetadata::new((6000, 6000), "test".to_string()));
}