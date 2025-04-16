pub mod action;
pub mod line;
use bevy::{color::{Color, HexColorError, Srgba}, ecs::component::Component};

pub trait HexColor{
    fn hex(str: &str) -> Result<Color, HexColorError>;
}
impl HexColor for Color {
    fn hex(str: &str) -> Result<Color, HexColorError> {
        let srgba = Srgba::hex(str)?;
        Ok(Color::from(srgba))
    }
}

#[derive(Component)]
pub struct InHandItemSprite;

#[derive(Component)]
pub struct InHandItem;