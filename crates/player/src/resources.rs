use bevy::ecs::{entity::Entity, system::{Commands, Resource}};
use crate::hand::InHandItem;

#[derive(Resource,Default)]
pub struct PlayerState{
    item_in_hands: Option<Entity>,
    pub direction: PlayerDirection
}

impl PlayerState{
    pub fn get_item_in_hands(&self) -> Option<Entity> {
        self.item_in_hands
    }
    pub fn set_item_in_hands(&mut self, item: Option<Entity>, command: &mut Commands){ 
        if let Some(item) = item {
            command.entity(item).insert(InHandItem);
        }
        if let Some(old_item) = self.item_in_hands {
            command.entity(old_item).remove::<InHandItem>();
        }
        self.item_in_hands = item;
    }

    pub fn has_item_in_hands(&self) -> bool {
        self.item_in_hands.is_some()
    }
}

#[derive(Default, Debug)]
pub enum PlayerDirection{
    Forward,
    #[default]
    Backward,
    Left,
    Right
}

