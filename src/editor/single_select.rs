use crate::general_controls::{ControlMode, GeneralControls, SelectCell};
use crate::module::Cell;
use crate::select_mode::{MoveIndicatorAxis, Selected};
use crate::utils::{select_cell_locked, select_cell_physics, select_entity, select_point};
use crate::world::{GroundPlain, MainCamera};
use avian3d::prelude::{Collider, SpatialQuery};
use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_enhanced_input::prelude::*;
use std::time::Duration;

pub fn plugin(app: &mut App) {
    app.add_input_context::<SingleSelect>()
        .add_observer(add_single_select)
        .add_observer(remove_single_select)
        .add_observer(start_toggle_move_or_select)
        .add_observer(complete_toggle_move_or_select)
        .add_observer(apply_move_self)
        .add_observer(apply_move_selection)
        .add_observer(apply_select)
        .add_observer(trigger_move_self)
        .add_observer(trigger_move_selection)
        .add_systems(Update, trigger_move_self_or_selection);
}

#[derive(InputAction)]
#[action_output(bool)]
struct ToggleMoveOrSelect;

#[derive(InputAction)]
#[action_output(bool)]
struct Select;

#[derive(InputAction)]
#[action_output(Vec3)]
struct MoveSelf;

#[derive(InputAction)]
#[action_output(Vec3)]
struct MoveSelection;

#[derive(Event)]
struct TriggerMoveSelf(Vec2);

#[derive(Event)]
struct TriggerMoveSelection(Vec2);

#[derive(Component, Default, Clone)]
pub struct SingleSelect;

#[derive(Component)]
pub struct TimeOnToggleMoveOrSelect(Duration);

fn add_single_select(event: On<Add, SingleSelect>, mut commands: Commands) {
    commands.entity(event.entity).insert(actions!(
        SingleSelect[
            (Action::<ToggleMoveOrSelect>::new(), bindings!(MouseButton::Left)),
            Action::<MoveSelf>::new(),
            Action::<MoveSelection>::new(),
            Action::<Select>::new(),
        ]
    ));
}

fn remove_single_select(event: On<Remove, SingleSelect>, mut commands: Commands) {
    commands
        .entity(event.entity)
        .despawn_related::<Actions<SingleSelect>>();
}

fn start_toggle_move_or_select(
    event: On<Start<ToggleMoveOrSelect>>,
    mut commands: Commands,
    spatial_query: SpatialQuery,
    time: Res<Time>,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    s_selected_move_indicator_axis: Option<
        Single<Entity, (With<MoveIndicatorAxis>, With<Selected>)>,
    >,
    q_move_indicator_axis: Query<Entity, With<MoveIndicatorAxis>>,
) {
    if let Some(selected_move_indicator_axis) = s_selected_move_indicator_axis {
        commands
            .entity(*selected_move_indicator_axis)
            .remove::<Selected>();
    }

    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cursor_position) = s_window.cursor_position() else {
        return;
    };

    if let Some(entity) = select_entity(spatial_query, camera, global_transform, cursor_position)
        && q_move_indicator_axis.contains(entity)
    {
        commands.entity(entity).insert(Selected);
    }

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
    s_selected_move_indicator_axis: Option<
        Single<Entity, (With<MoveIndicatorAxis>, With<Selected>)>,
    >,
) {
    if let Some(selected_move_indicator_axis) = s_selected_move_indicator_axis {
        commands
            .entity(*selected_move_indicator_axis)
            .remove::<Selected>();
    }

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

fn trigger_move_self_or_selection(
    mut commands: Commands,
    mut mouse_motion: MessageReader<MouseMotion>,
    s_toggle_move: Single<&Action<ToggleMoveOrSelect>>,
    s_selected_move_indicator_axis: Option<Single<(), (With<MoveIndicatorAxis>, With<Selected>)>>,
) {
    if !***s_toggle_move {
        return;
    }

    let mut accumulated_mouse_movement = Vec2::ZERO;
    for ev in mouse_motion.read() {
        accumulated_mouse_movement += ev.delta;
    }

    match s_selected_move_indicator_axis {
        None => commands.trigger(TriggerMoveSelf(accumulated_mouse_movement)),
        Some(_) => commands.trigger(TriggerMoveSelection(accumulated_mouse_movement)),
    }
}

fn trigger_move_self(
    event: On<TriggerMoveSelf>,
    mut commands: Commands,
    ground_plain: Res<State<GroundPlain>>,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    s_move: Single<Entity, With<Action<MoveSelf>>>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cursor_position) = s_window.cursor_position() else {
        return;
    };

    let current_ground_position =
        select_point(camera, global_transform, cursor_position, **ground_plain, 0)
            .unwrap_or(Vec3::ZERO);
    let previous_ground_position = select_point(
        camera,
        global_transform,
        cursor_position - event.0,
        **ground_plain,
        0,
    )
    .unwrap_or(Vec3::ZERO);

    let change = previous_ground_position - current_ground_position;

    commands.entity(*s_move).insert(ActionMock::once(
        TriggerState::Fired,
        change * (Vec3::ONE - ground_plain.normal().abs()),
    ));
}

fn trigger_move_selection(
    event: On<TriggerMoveSelection>,
    mut commands: Commands,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    s_move: Single<Entity, With<Action<MoveSelection>>>,
    s_selected_move_indicator_axis: Single<(&Transform, &MoveIndicatorAxis), With<Selected>>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cursor_position) = s_window.cursor_position() else {
        return;
    };

    let (transform, axis) = s_selected_move_indicator_axis.into_inner();

    let ground_plain = GroundPlain::from(axis.as_vec3());

    let current_cell = select_cell_locked(
        camera,
        global_transform,
        cursor_position,
        ground_plain,
        transform.translation,
    )
    .unwrap_or(Vec3::ZERO);
    let previous_cell = select_cell_locked(
        camera,
        global_transform,
        cursor_position - event.0,
        ground_plain,
        transform.translation,
    )
    .unwrap_or(Vec3::ZERO);

    let change = current_cell - previous_cell;

    commands
        .entity(*s_move)
        .insert(ActionMock::once(TriggerState::Fired, change));
}

fn apply_move_self(
    event: On<Fire<MoveSelf>>,
    mut s_transform: Single<&mut Transform, (With<GeneralControls>, Without<MainCamera>)>,
) {
    s_transform.translation += event.value
}

fn apply_move_selection(
    event: On<Fire<MoveSelection>>,
    mut q_selected_cells: Query<&mut Transform, (With<Cell>, With<Selected>)>,
) {
    for mut transform in q_selected_cells.iter_mut() {
        transform.translation += event.value;
    }
}

fn apply_select(
    _: On<Fire<Select>>,
    mut commands: Commands,
    spatial_query: SpatialQuery,
    ground_plain: Res<State<GroundPlain>>,
    mode: Res<State<ControlMode>>,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    q_selected_cells: Query<Entity, With<Selected>>,
    q_targets: Query<&GlobalTransform, With<Collider>>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cursor_position) = s_window.cursor_position() else {
        return;
    };

    let Some(cell) = select_cell_physics(
        spatial_query,
        q_targets,
        camera,
        global_transform,
        cursor_position,
        **ground_plain,
        0,
        mode.should_select_hit_cell(),
    ) else {
        return;
    };

    for selected_cell in q_selected_cells.iter() {
        commands.entity(selected_cell).remove::<Selected>();
    }

    commands.trigger(SelectCell(cell.as_ivec3()))
}
