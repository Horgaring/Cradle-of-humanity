use bevy::{ecs::system::EntityCommand, prelude::*};

pub struct Entity {
    name: String,
    strength: i32,
    max_strength: i32,
}
#[derive(Component,Clone, Copy)]
pub struct Cell {
    pub id: bevy::prelude::Entity,

    pub x: usize,
    pub y: usize,
    pub entity: Option<EntityCell>,
    pub is_free: bool,
}
#[derive(Component,Clone, Copy)]
pub struct EntityCell {
    pub id: bevy::prelude::Entity,
}
impl DropZone for Cell {
    fn can_drop(&self, x: f32, y: f32, world: &mut World) -> bool {
        let (style, transform) = world.query::<(&Style,&GlobalTransform)>().get_mut(world, self.id).unwrap();
        let size: (f32, f32) = match (style.width, style.height) {
            (Val::Px(width), Val::Px(height)) => (width, height),
            _ => unreachable!(),
        };
        let x_min = transform.affine().translation.x - size.0 / 2.;
        let y_min = transform.affine().translation.y - size.1 / 2.;
        let x_max = transform.affine().translation.x + size.0 / 2.;
        let y_max = transform.affine().translation.y + size.1 / 2.;
        if x >= x_min && x <= x_max && y >= y_min && y <= y_max {
            true
        } else {
            false
        }
    }

    fn drop(&mut self, mut world: &mut World,entity_cell: EntityCell) {
        self.entity = Some(entity_cell);
        self.is_free = false;
        let id = self.entity.as_mut().unwrap().id;
        world.commands().entity(self.id).add_child(self.entity.as_mut().unwrap().id);
        let mut style = world.query::<&mut Style>().get_mut(world, id).unwrap();
        style.left = Val::Px(0.0);
        style.top = Val::Px(0.0);
    }
}
pub trait DropZone {
    fn can_drop(&self, x: f32, y: f32, world: &mut World) -> bool;
    fn drop(&mut self, world: &mut World,entity_cell: EntityCell);
}
