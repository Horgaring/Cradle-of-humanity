use bevy::prelude::*;

#[derive(Component, Clone, Eq, Hash, PartialEq)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon_info: IconInfo,
}
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub struct IconInfo {
    pub x: i32,
    pub y: i32,
    pub rotation: Rotate
}
impl IconInfo {
    pub fn bounding_box_size(&self) -> (i32, i32) {
        match self.rotation {
            Rotate::Right => (self.x, self.y),
            Rotate::Left => (self.x, self.y),
            Rotate::Up => (self.y, self.x),
            Rotate::Down => (self.y, self.x),
        }
    }

    pub fn rotate(&mut self) {
        match self.rotation {
            Rotate::Right => self.rotation = Rotate::Down,
            Rotate::Left => self.rotation = Rotate::Up,
            Rotate::Up => self.rotation = Rotate::Right,
            Rotate::Down => self.rotation = Rotate::Left,
        }
    }

    pub fn rotation_angle(&self) -> f32 {
        match self.rotation {
            Rotate::Right => 0.,
            Rotate::Left => std::f32::consts::PI,
            Rotate::Up => std::f32::consts::FRAC_PI_2,
            Rotate::Down => -std::f32::consts::FRAC_PI_2,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rotate{
    Right,
    Left,
    Up,
    Down
}
