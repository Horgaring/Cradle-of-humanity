use bevy::ecs::system::EntityCommand;
use bevy::ecs::world;
use bevy::input::mouse::MouseButtonInput;
use bevy::prelude::*;

use crate::models::entity::{Cell, EntityCell};

use super::container::CELL_SIZE;

#[derive(Resource)]
pub struct Interaction {
    //entity: Entity,
    pub active_entity: Option<Entity>,
    pub offset: Vec2,
    
}

impl Interaction {
    pub fn is_active(interaction: Res<Interaction>) -> bool {
        interaction.active_entity.is_some()
    }
}

pub fn grab_entity(
    windows: Query<&Window>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut interaction: ResMut<Interaction>,
    mut query: Query<(
        Entity,
        &mut Style,
        &mut GlobalTransform,
        &EntityCell,
        &mut BackgroundColor,
    )>,
) {
    let window = windows.single();
    if buttons.pressed(MouseButton::Left) && interaction.active_entity.is_none() {
        for ( entity,style, mut transform, entity_cell, mut color) in query.iter_mut() {
            let size: (f32, f32) = match (style.width, style.height) {
                (Val::Px(width), Val::Px(height)) => (width, height),
                _ => unreachable!(),
            };
            let x_min = transform.affine().translation.x - size.0 / 2.;
            let y_min = transform.affine().translation.y - size.1 / 2.;
            let x_max = transform.affine().translation.x + size.0 / 2.;
            let y_max = transform.affine().translation.y + size.1 / 2.;
            let z_current = transform.affine().translation.z;
            let cursor_pos = window.cursor_position().unwrap();
            if cursor_pos.x >= x_min
                && cursor_pos.x <= x_max
                && cursor_pos.y >= y_min
                && cursor_pos.y <= y_max
            {
                interaction.active_entity = Some(entity);
                color.0 = Color::linear_rgba(0.0, 0.0, 0.0, 0.5);
                interaction.offset = Vec2::new(cursor_pos.x - x_min, cursor_pos.y - y_min);

                println!(
                    "{} {} {} {} {} {}",
                    x_min, x_max, y_min, y_max, cursor_pos.x, cursor_pos.y
                );
            }
        }
    }
    if interaction.active_entity.is_some() {
        if let Some(cursor) = window.cursor_position() {
            let (x, y) = (cursor.x, cursor.y);
            let mut style = query.get_mut(interaction.active_entity.unwrap()).unwrap().1;
            style.top = Val::Px(y -  interaction.offset.y );
            style.left = Val::Px(x - interaction.offset.x );
        }
    }
}


pub fn drop_entity(
    mut query: Query<(&mut BackgroundColor,&mut GlobalTransform),Without<Cell>>,
    mut cells_query: Query<(&mut Cell,&mut GlobalTransform, &mut Style)>,
    mut interaction: ResMut<Interaction>,
    mut commands: Commands
) {
    let (mut color, mut transform) = query.get_mut(interaction.active_entity.unwrap()).unwrap();
    color.0 = Color::linear_rgba(0.0, 0.0, 0.0, 1.);
    for (mut cell,mut cell_Transform,mut style) in cells_query.iter_mut() {
        let x_min = cell_Transform.affine().translation.x - CELL_SIZE / 2.;
        let y_min = cell_Transform.affine().translation.y - CELL_SIZE / 2.;
        let x_max = cell_Transform.affine().translation.x + CELL_SIZE / 2.;
        let y_max = cell_Transform.affine().translation.y + CELL_SIZE / 2.;
        if transform.affine().translation.x >= x_min
            && transform.affine().translation.x <= x_max
            && transform.affine().translation.y >= y_min
            && transform.affine().translation.y <= y_max
        {
            style.left = Val::Px(0.0);
            style.top = Val::Px(0.0);
            commands.entity(cell.id).add_child(interaction.active_entity.unwrap());

            
            break;
        }
    }
    interaction.active_entity = None;
}
