use crate::general_controls::ControlMode;
use crate::multi_select::{
    MultiSelectBetweenCell, MultiSelectEndCell, MultiSelectStartCell, MultiSelectType, SelectArea,
};
use crate::select_mode::Selected;
use crate::utils::{select_cell, select_cell_locked, select_cell_physics};
use crate::world::{GroundPlain, MainCamera};
use avian3d::prelude::{Collider, SpatialQuery};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_enhanced_input::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_input_context::<MultiSelect3D>()
        .add_sub_state::<MultiSelect3DState>()
        .add_observer(add_multi_select_3d)
        .add_observer(remove_multi_select_3d)
        .add_observer(start_select)
        //.add_observer(fire_select)
        .add_observer(complete_select_between.run_if(in_state(MultiSelect3DState::Between)))
        .add_observer(complete_select_end.run_if(in_state(MultiSelect3DState::End)))
        .add_systems(OnEnter(MultiSelect3DState::Start), enter_select_start)
        .add_systems(OnEnter(MultiSelect3DState::Between), enter_select_between)
        .add_systems(OnEnter(MultiSelect3DState::End), enter_select_end)
        .add_systems(
            Update,
            (
                in_start_select.run_if(in_state(MultiSelect3DState::Start)),
                in_between_select.run_if(in_state(MultiSelect3DState::Between)),
                in_end_select.run_if(in_state(MultiSelect3DState::End)),
            ),
        );
}

#[derive(InputAction)]
#[action_output(bool)]
struct Select;

#[derive(SubStates, Eq, PartialEq, Clone, Copy, Hash, Debug, Default)]
#[source(MultiSelectType = MultiSelectType::Multi3D)]
pub enum MultiSelect3DState {
    #[default]
    Unset,
    Start,
    Between,
    End,
}

#[derive(Component, Default, Clone)]
pub struct MultiSelect3D;

fn add_multi_select_3d(event: On<Add, MultiSelect3D>, mut commands: Commands) {
    commands.entity(event.entity).insert(actions!(
        MultiSelect3D[
            (Action::<Select>::new(), bindings!(MouseButton::Left)),
        ]
    ));
}

fn remove_multi_select_3d(event: On<Remove, MultiSelect3D>, mut commands: Commands) {
    commands
        .entity(event.entity)
        .despawn_related::<Actions<MultiSelect3D>>();
}

fn start_select(
    _: On<Start<Select>>,
    state: Res<State<MultiSelect3DState>>,
    mut next_state: ResMut<NextState<MultiSelect3DState>>,
) {
    match **state {
        MultiSelect3DState::Unset => next_state.set(MultiSelect3DState::Start),
        MultiSelect3DState::Start => next_state.set(MultiSelect3DState::Between),
        MultiSelect3DState::Between => next_state.set(MultiSelect3DState::End),
        MultiSelect3DState::End => {}
    }
}

fn enter_select_start(
    mut commands: Commands,
    spatial_query: SpatialQuery,
    ground_plain: Res<State<GroundPlain>>,
    mode: Res<State<ControlMode>>,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    s_start: Option<Single<&mut Transform, With<MultiSelectStartCell>>>,
    q_selected_cells: Query<Entity, With<Selected>>,
    q_targets: Query<&GlobalTransform, With<Collider>>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cursor_position) = s_window.cursor_position() else {
        return;
    };

    for selected_cell in q_selected_cells.iter() {
        commands.entity(selected_cell).remove::<Selected>();
    }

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

    let Some(mut start) = s_start else {
        commands.spawn_scene(bsn! {
            Name("Multi Select Start Cell")
            Transform {
                translation: {cell},
            }
            MultiSelectStartCell
        });
        return;
    };

    start.translation = cell;
}

fn enter_select_between(
    mut commands: Commands,
    ground_plain: Res<State<GroundPlain>>,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    s_start: Single<&Transform, With<MultiSelectStartCell>>,
    s_between: Option<
        Single<&mut Transform, (With<MultiSelectBetweenCell>, Without<MultiSelectStartCell>)>,
    >,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cursor_position) = s_window.cursor_position() else {
        return;
    };

    let distance_to_ground =
        (s_start.translation * ground_plain.normal().abs()).element_sum() as i32;

    let Some(cell) = select_cell(
        camera,
        global_transform,
        cursor_position,
        **ground_plain,
        distance_to_ground,
    ) else {
        return;
    };

    let Some(mut between) = s_between else {
        commands.spawn_scene(bsn! {
            Name("Multi Select Between Cell")
            Transform {
                translation: {cell},
            }
            MultiSelectBetweenCell
        });
        return;
    };

    between.translation = cell;
}

fn enter_select_end(
    mut commands: Commands,
    ground_plain: Res<State<GroundPlain>>,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    s_between: Single<&Transform, With<MultiSelectBetweenCell>>,
    s_end: Option<
        Single<&mut Transform, (With<MultiSelectEndCell>, Without<MultiSelectBetweenCell>)>,
    >,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cursor_position) = s_window.cursor_position() else {
        return;
    };

    let Some(cell) = select_cell_locked(
        camera,
        global_transform,
        cursor_position,
        **ground_plain,
        s_between.translation,
    ) else {
        return;
    };

    let Some(mut end) = s_end else {
        commands.spawn_scene(bsn! {
            Name("Multi Select Ending Cell")
            Transform {
                translation: {cell},
            }
            MultiSelectEndCell
        });
        return;
    };

    end.translation = cell;
}

fn in_start_select(
    spatial_query: SpatialQuery,
    ground_plain: Res<State<GroundPlain>>,
    mode: Res<State<ControlMode>>,
    mut next_state: ResMut<NextState<MultiSelect3DState>>,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    s_start: Single<&Transform, With<MultiSelectStartCell>>,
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

    if s_start.translation == cell {
        return;
    }

    next_state.set(MultiSelect3DState::Between);
    return;
}

fn in_between_select(
    ground_plain: Res<State<GroundPlain>>,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    s_start: Single<&Transform, With<MultiSelectStartCell>>,
    s_between: Single<(&mut Transform, &MultiSelectBetweenCell), Without<MultiSelectStartCell>>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cursor_position) = s_window.cursor_position() else {
        return;
    };

    let distance_to_ground =
        (s_start.translation * ground_plain.normal().abs()).element_sum() as i32;

    let Some(cell) = select_cell(
        camera,
        global_transform,
        cursor_position,
        **ground_plain,
        distance_to_ground,
    ) else {
        return;
    };

    let (mut between_transform, between_cell) = s_between.into_inner();

    if s_start.translation == cell {
        return;
    }

    between_transform.translation = cell;
    return;
}

fn in_end_select(
    ground_plain: Res<State<GroundPlain>>,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    s_between: Single<&Transform, With<MultiSelectBetweenCell>>,
    mut s_end: Single<&mut Transform, (With<MultiSelectEndCell>, Without<MultiSelectBetweenCell>)>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cursor_position) = s_window.cursor_position() else {
        return;
    };

    let Some(cell) = select_cell_locked(
        camera,
        global_transform,
        cursor_position,
        **ground_plain,
        s_between.translation,
    ) else {
        return;
    };

    s_end.translation = cell;
}

fn complete_select_between(
    _: On<Complete<Select>>,
    mut next_state: ResMut<NextState<MultiSelect3DState>>,
) {
    next_state.set(MultiSelect3DState::End);
}

fn complete_select_end(
    _: On<Complete<Select>>,
    mut commands: Commands,
    mut next_multi_select_state: ResMut<NextState<MultiSelect3DState>>,
    s_start: Single<(Entity, &Transform), With<MultiSelectStartCell>>,
    s_between: Single<Entity, With<MultiSelectBetweenCell>>,
    s_end: Single<(Entity, &Transform), With<MultiSelectEndCell>>,
) {
    let start = s_start.1.translation.as_ivec3();
    let end = s_end.1.translation.as_ivec3();

    commands.trigger(SelectArea { start, end });

    next_multi_select_state.set(MultiSelect3DState::Unset);
    commands.entity(s_start.0).despawn();
    commands.entity(*s_between).despawn();
    commands.entity(s_end.0).despawn();
}
