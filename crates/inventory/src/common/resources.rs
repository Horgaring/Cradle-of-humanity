use bevy::{ecs::{entity::Entity, system::{Res, Resource}}, math::Vec2};
use coh_item::models::entity::Rotate;

#[derive(Resource)]
pub(crate) struct InventoryState {
    //entity: Entity,
    pub active_entity: Option<Entity>,
    pub old_slot: Option<Entity>,
    pub old_rotate: Option<Rotate>,
    pub offset: Vec2,
    canvas: Entity,
}

impl InventoryState {
    pub fn new(canvas: Entity) -> Self {
        InventoryState {
            active_entity: None,
            old_slot: None,
            old_rotate: None,
            offset: Vec2::new(0., 0.),
            canvas,
        }
    }
    pub fn is_active(interaction: Res<InventoryState>) -> bool {
        interaction.active_entity.is_some()
    }

    pub fn get_canvas(&self) -> Entity{
        self.canvas
    }
}

#[derive(Resource,Default)]
pub struct PlayerState{
    pub(crate) item_in_hands: Option<Entity>
}
impl PlayerState{
    pub fn get_item_in_hands(&self) -> Option<Entity>{
        self.item_in_hands
    }

    pub fn has_item_in_hands(&self) -> bool{
        self.item_in_hands.is_some()
    }
}
