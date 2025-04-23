use bevy::{
    app::{ Plugin, Update },
    asset::AssetServer,
    ecs::{ query::With, system::{ Commands, Local, Query, Res } },
    render::camera::Camera,
    transform::components::{ GlobalTransform, Transform },
    ui::IsDefaultUiCamera,
    window::PrimaryWindow,
};
use bevy_egui::{ egui::{ self }, EguiContext, EguiPlugin };

use crate::manager::{ spawn_item, ItemManager };

pub struct ItemDebugPlugin;

impl Plugin for ItemDebugPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(EguiPlugin);
        app.add_systems(Update, debug);
    }
}

fn debug(
    mut q_ctx: Query<&mut EguiContext, With<PrimaryWindow>>,
    item_manager: Res<ItemManager>,
    mut name: Local<String>,
    mut commands: Commands,
    textures: Res<AssetServer>,
    q_camera: Query<(&Camera, &GlobalTransform), With<IsDefaultUiCamera>>
) {
    let Ok(mut ctx) = q_ctx.get_single_mut() else {
        return;
    };
    egui::Window
        ::new("Item manager")
        .movable(true)
        .resizable(true)
        .show(ctx.get_mut(), |ui| {
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut *name);
                if ui.button("Clear").clicked() {
                    name.clear();
                }
            });

            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.vertical(|ui| {
                    item_manager.items
                        .iter()
                        .filter(|item| item.0.contains(&*name))
                        .for_each(|item| {
                            let button = ui.add_sized(
                                [ui.available_width(), 20.0],
                                egui::Button::new(item.0.clone())
                            );
                            if button.clicked() {
                                spawn_item(
                                    item_manager.get_item_by_id(item.0).unwrap(),
                                    &mut commands,
                                    &textures,
                                    Transform::from_translation(q_camera.single().1.translation())
                                );
                            }
                        })
                });
            });
        });
}
