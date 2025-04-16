use bevy::{ecs::component::Component, math::Vec2};


#[derive(Component)]
pub struct Bullet{
    pub direction: Vec2,
    pub speed: f32,
    pub range: f32,
}

#[derive(Component)]
pub struct Damage(pub f32);

#[derive(Component)]
pub struct StructureDamage(pub f32);