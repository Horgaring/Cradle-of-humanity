use bevy::{
    app::{ Plugin, Startup, Update },
    color::Color,
    ecs::{
        component::Component, entity::Entity, event::{Event, EventWriter}, query::{ QueryState, With }, system::*, world::World
    },
    hierarchy::{ BuildChildren, ChildBuild },
    input::{ keyboard::KeyCode, ButtonInput },
    render::view::Visibility,
    time::Time,
    ui::*,
    utils::{ default, info },
};
use bevy_widgets::widgets::progressbar::horizontal_bar::*;
use coh_common::{ action::*, HexColor };

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(ProgressBarWidgetPlugin)
            .add_systems(Startup, setup)
            .add_systems(Update, (update_progress, test_send_action))
            .insert_resource(ActionQueue::new());
    }
}
#[derive(Component)]
struct ProgressBarMarker;

fn setup(mut commands: Commands) {
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            width: Val::Vw(100.0),
            height: Val::Vh(100.0),
            display: Display::Flex,
            align_items: AlignItems::End,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|parent| {
            let mut slot_container = parent.spawn(Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                ..default()
            });
            spawn_progress_bar(&mut slot_container);
            spawn_slots(&mut slot_container);
        });
}

fn spawn_slots(mut slot_container: &mut EntityCommands<'_>) {
    slot_container.with_children(|parent| {
        parent.spawn((
            Node {
                width: Val::Px(400.0),
                height: Val::Px(50.0),
                ..default()
            },
            BackgroundColor(Color::hex("#ff0000").unwrap()),
        ));
    });
}

fn spawn_progress_bar<'a>(mut commands: &mut EntityCommands<'a>) -> Entity {
    let mut progressbar = ProgressBar::new(100.0);
    progressbar.step = 10.0;
    let mut entity: Entity = Entity::from_raw(0);
    commands.with_children(|parent| {
        let id = parent
            .spawn((
                Node {
                    width: Val::Px(400.0),
                    height: Val::Px(50.0),
                    right: Val::Auto,
                    left: Val::Auto,
                    border: UiRect::all(Val::Px(1.0)),

                    ..default()
                },
                BorderColor(Color::WHITE),
                progressbar,
                ProgressBarMarker,
                Visibility::Hidden,
            ))
            .with_children(|parent| {
                // Заполняемая часть прогресс-бара
                parent.spawn((
                    Node {
                        width: Val::Percent(0.0), // начинаем с 0%
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::hex("#838383").unwrap()),
                    ProgressBarFill,
                ));
            })
            .id();
        entity = id;
    });
    entity
}

fn update_progress(
    mut world: &mut World,
    params: &mut SystemState<(Res<Time>, ResMut<ActionQueue>)>,
    mut q: &mut QueryState<(&mut ProgressBar, &mut Visibility), With<ProgressBarMarker>>,
    mut active: Local<bool>
) {
    let (time, mut action_queue) = params.get_mut(world);
    let delta = time.delta_secs();
    let has_action = action_queue.front().is_some();
    let action = if has_action { action_queue.front().unwrap().get_timer_step() } else { 1.0 };

    let (mut progress, mut vis) = q.single_mut(world);
    if !*active 
        && has_action {
        progress.step = action;
        *active = true;
    }
    if *active {
        progress.current += progress.step * delta;
        *vis = Visibility::Visible;
        if progress.current >= progress.get_max() {
            *active = false;
            progress.current = 0.0;
            *vis = Visibility::Hidden;
            let (_, mut action_queue) = params.get_mut(world);
            let mut action = action_queue.pop().unwrap();
            info(action_queue.len());
            action.execute(world);
        }
    }
}

fn test_send_action(mut queue: ResMut<ActionQueue>, keys: Res<ButtonInput<KeyCode>>) {
    if keys.just_pressed(KeyCode::KeyP) {
        queue.in_queue(Box::new(TestAction { step: 10.0 }));
    }
}

struct TestAction {
    pub step: f32,
}

impl Action for TestAction {
    fn execute(&mut self, world: &mut World) {}

    fn get_timer_step(&self) -> f32 {
        self.step
    }
}

#[derive(Event)]
struct ExecuteActionEvent(Box<dyn Action>);
