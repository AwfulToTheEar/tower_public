use crate::general_controls::{GeneralControls, SelectedCell};
use crate::utils::select_cell;
use crate::world::MainCamera;
use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_enhanced_input::prelude::*;
use std::time::Duration;

pub fn plugin(app: &mut App) {
    app.add_input_context::<SingleSelect>()
        .add_observer(add_single_select)
        .add_observer(start_toggle_move_or_select)
        .add_observer(complete_toggle_move_or_select)
        .add_observer(apply_move)
        .add_observer(apply_select)
        .add_systems(Update, trigger_move);
}

#[derive(InputAction)]
#[action_output(bool)]
struct ToggleMoveOrSelect;

#[derive(InputAction)]
#[action_output(bool)]
struct Select;

#[derive(InputAction)]
#[action_output(Vec2)]
struct Move;

#[derive(Component, Default, Clone)]
pub struct SingleSelect;

#[derive(Component)]
pub struct TimeOnToggleMoveOrSelect(Duration);

fn add_single_select(event: On<Add, SingleSelect>, mut commands: Commands) {
    commands.entity(event.entity).insert(actions!(
        SingleSelect[
            (Action::<ToggleMoveOrSelect>::new(), bindings!(MouseButton::Left)),
            Action::<Move>::new(),
            Action::<Select>::new(),
        ]
    ));
}

fn start_toggle_move_or_select(
    event: On<Start<ToggleMoveOrSelect>>,
    mut commands: Commands,
    time: Res<Time>,
) {
    commands
        .entity(event.context)
        .insert(TimeOnToggleMoveOrSelect(time.elapsed()));
}

fn complete_toggle_move_or_select(
    event: On<Complete<ToggleMoveOrSelect>>,
    mut commands: Commands,
    time: Res<Time>,
    q_time_on_toggle_move_or_selects: Query<&TimeOnToggleMoveOrSelect>,
    s_select: Single<Entity, With<Action<Select>>>,
) {
    let Ok(time_on_toggle_move_or_select) = q_time_on_toggle_move_or_selects.get(event.context)
    else {
        return;
    };

    commands
        .entity(event.context)
        .remove::<TimeOnToggleMoveOrSelect>();

    if time.elapsed() - time_on_toggle_move_or_select.0 > Duration::from_millis(200) {
        return;
    }

    commands
        .entity(*s_select)
        .insert(ActionMock::once(TriggerState::Fired, true));
}

fn trigger_move(
    mut commands: Commands,
    mut mouse_motion: MessageReader<MouseMotion>,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    s_toggle_move: Single<&Action<ToggleMoveOrSelect>>,
    s_move: Single<Entity, With<Action<Move>>>,
) {
    if !***s_toggle_move {
        return;
    }

    let mut accumulated_mouse_movement = Vec2::ZERO;
    for ev in mouse_motion.read() {
        accumulated_mouse_movement += ev.delta;
    }

    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cursor_position) = s_window.cursor_position() else {
        return;
    };

    let Ok(current_position_ray) = camera.viewport_to_world(global_transform, cursor_position)
    else {
        return;
    };
    let Ok(previous_position_ray) = camera.viewport_to_world(
        global_transform,
        cursor_position - accumulated_mouse_movement,
    ) else {
        return;
    };

    let current_ground_position = current_position_ray.origin
        - current_position_ray.direction * current_position_ray.origin.y
            / current_position_ray.direction.y;
    let previous_ground_position = previous_position_ray.origin
        - previous_position_ray.direction * previous_position_ray.origin.y
            / previous_position_ray.direction.y;

    let change = previous_ground_position - current_ground_position;

    commands.entity(*s_move).insert(ActionMock::once(
        TriggerState::Fired,
        Vec2::new(change.x, change.z),
    ));
}

fn apply_move(
    event: On<Fire<Move>>,
    mut s_transform: Single<&mut Transform, (With<GeneralControls>, Without<MainCamera>)>,
) {
    s_transform.translation += Vec3::new(event.value.x, 0., event.value.y)
}

fn apply_select(
    _: On<Fire<Select>>,
    mut commands: Commands,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    q_selected_cells: Query<Entity, With<SelectedCell>>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cursor_position) = s_window.cursor_position() else {
        return;
    };

    let Some(cell) = select_cell(camera, global_transform, cursor_position) else {
        return;
    };

    for selected_cell in q_selected_cells.iter() {
        commands.entity(selected_cell).despawn();
    }

    commands.spawn_scene(bsn! {
        Name("Selected Cell")
        Transform {
            translation: {cell},
        }
        SelectedCell
    });
}
