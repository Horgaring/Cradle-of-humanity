use bevy::{
    asset::AssetServer,
    ecs::{ component::Component, query::{ With, Without }, system::* },
    hierarchy::{ BuildChildren, ChildBuild },
    math::UVec2,
    sprite::{ TextureAtlas, TextureAtlasLayout },
    ui::{ widget::ImageNode, Node, PositionType, Val },
    utils::default,
    window::*,
};

const CROSSHAIR_PATH: &str = "../assets/crosshair.png";
const CROSSHAIR_SIZE: f32 = 50.0;

pub(crate) fn draw_cursor(asset_server: Res<AssetServer>, mut commands: Commands) {
    let crosshair = asset_server.load(CROSSHAIR_PATH);
    let texture_atlas = TextureAtlasLayout::from_grid(UVec2::new(16, 16), 3, 1, None, None);

    let texture_atlas_handle = asset_server.add(texture_atlas);

    commands
        .spawn((
            ImageNode {
                image: crosshair.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: texture_atlas_handle.clone(),
                    index: 2,
                }),
                ..default()
            },
            Node {
                width: Val::Px(CROSSHAIR_SIZE),
                height: Val::Px(CROSSHAIR_SIZE),
                ..default()
            },
            CrosshairMarker(0.5),
        ))
        .with_children(|parent| {
            // left
            parent.spawn((
                ImageNode {
                    image: crosshair.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: texture_atlas_handle.clone(),
                        index: 0,
                    }),
                    ..default()
                },
                Node {
                    width: Val::Px(CROSSHAIR_SIZE),
                    height: Val::Px(CROSSHAIR_SIZE),
                    left: Val::Px(-CROSSHAIR_SIZE),
                    position_type: PositionType::Absolute,
                    ..default()
                },
                CrosshairLine,
            ));

            // right
            parent.spawn((
                ImageNode {
                    image: crosshair.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: texture_atlas_handle.clone(),
                        index: 0,
                    }),
                    ..default()
                },
                Node {
                    width: Val::Px(CROSSHAIR_SIZE),
                    height: Val::Px(CROSSHAIR_SIZE),
                    left: Val::Px(CROSSHAIR_SIZE),
                    position_type: PositionType::Absolute,
                    ..default()
                },
                CrosshairLine,
            ));

            // top
            parent.spawn((
                ImageNode {
                    image: crosshair.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: texture_atlas_handle.clone(),
                        index: 1,
                    }),
                    ..default()
                },
                Node {
                    width: Val::Px(CROSSHAIR_SIZE),
                    height: Val::Px(CROSSHAIR_SIZE),
                    top: Val::Px(-CROSSHAIR_SIZE),
                    position_type: PositionType::Absolute,
                    ..default()
                },
                CrosshairLine,
            ));

            // bottom
            parent.spawn((
                ImageNode {
                    image: crosshair.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: texture_atlas_handle.clone(),
                        index: 1,
                    }),
                    ..default()
                },
                Node {
                    width: Val::Px(CROSSHAIR_SIZE),
                    height: Val::Px(CROSSHAIR_SIZE),
                    top: Val::Px(CROSSHAIR_SIZE),
                    position_type: PositionType::Absolute,
                    ..default()
                },
                CrosshairLine,
            ));
        });
}

pub(crate) fn update_cursor(
    windows: Query<&mut Window, With<PrimaryWindow>>,
    mut q_crosshair: Query<(&mut Node, &CrosshairMarker), Without<CrosshairLine>>,
    mut q_crosshair_line: Query<&mut Node, With<CrosshairLine>>
) {
    let Ok((mut node, crosshair)) = q_crosshair.get_single_mut() else {
        return;
    };
    let window = windows.single();
    let vec = window.cursor_position().unwrap_or_default();
    node.left = Val::Px(vec.x - CROSSHAIR_SIZE / 2.0);
    node.top = Val::Px(vec.y - CROSSHAIR_SIZE / 2.0);

    if crosshair.0 == 0.0 {
        return;
    }
    for mut line in q_crosshair_line.iter_mut() {
        let left = match line.left {
            Val::Px(x) => x,
            _ => 0.0,
        };
        let top = match line.top {
            Val::Px(x) => x,
            _ => 0.0,
        };
        line.left = Val::Px(
            CROSSHAIR_SIZE * (if left == 0.0 { 0.0 } else { left.signum() }) * crosshair.0
        );
        line.top = Val::Px(
            CROSSHAIR_SIZE * (if top == 0.0 { 0.0 } else { top.signum() }) * crosshair.0
        );
    }
}

#[derive(Component)]
pub struct CrosshairMarker(f32);

#[derive(Component)]
pub struct CrosshairLine;
