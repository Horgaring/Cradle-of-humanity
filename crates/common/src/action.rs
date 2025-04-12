use std::collections::VecDeque;
use bevy::ecs::{system::Resource, world::World};

pub trait Action: Send + Sync{
    fn execute(
        &mut self,
        world: &mut World
    );
    /// Get a timer step in seconds
    /// 
    /// Indicates how many seconds until the action is launched.
    fn get_timer_step(&self) -> f32;
}

#[derive(Resource)]
pub struct ActionQueue{
    actions: VecDeque<Box<dyn Action>>
}
impl ActionQueue {
    pub fn in_queue(&mut self,action: Box<dyn Action>){
        self.actions.push_back(action);
    }

    pub fn pop(&mut self) -> Option<Box<(dyn Action + 'static)>>{
        self.actions.pop_front()
    }

    #[allow(clippy::borrowed_box)]
    pub fn front(&self) -> Option<&Box<dyn Action>> {
        self.actions.front()
    }

    pub fn new() -> Self{
        Self{actions: VecDeque::new()}
    }
    
    /// Return the number of actions in the queue
    pub fn len(&self) -> usize{
        self.actions.len()
    }

    pub fn is_empty(&self) -> bool{
        self.actions.is_empty()
    }
}

impl Default for ActionQueue {
    fn default() -> Self {
        Self::new()
    }
}