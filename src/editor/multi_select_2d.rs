use crate::general_controls::ControlMode;
use crate::module::Cell;
use crate::multi_select::{MultiSelectEndCell, MultiSelectStartCell, SelectArea};
use crate::multi_select_3d::MultiSelect3D;
use crate::select_mode::Selected;
use crate::utils::{select_cell, select_cell_physics};
use crate::world::{GroundPlain, MainCamera};
use avian3d::prelude::{Collider, SpatialQuery};
use bevy::math::bounding::Aabb3d;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_enhanced_input::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_input_context::<MultiSelect2D>()
        .add_observer(add_multi_select_2d)
        .add_observer(remove_multi_select_2d)
        .add_observer(start_select)
        .add_observer(fire_select)
        .add_observer(complete_select);
}

#[derive(InputAction)]
#[action_output(bool)]
struct Select;

#[derive(Component, Default, Clone)]
pub struct MultiSelect2D;

fn add_multi_select_2d(event: On<Add, MultiSelect2D>, mut commands: Commands) {
    commands.entity(event.entity).insert(actions!(
        MultiSelect2D[
            (Action::<Select>::new(), bindings!(MouseButton::Left)),
        ]
    ));
}

fn remove_multi_select_2d(event: On<Remove, MultiSelect2D>, mut commands: Commands) {
    commands
        .entity(event.entity)
        .despawn_related::<Actions<MultiSelect2D>>();
}

fn start_select(
    _: On<Start<Select>>,
    mut commands: Commands,
    spatial_query: SpatialQuery,
    ground_plain: Res<State<GroundPlain>>,
    mode: Res<State<ControlMode>>,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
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

    commands.spawn_scene(bsn! {
        Name("Multi Select Starting Cell")
        Transform {
            translation: {cell},
        }
        MultiSelectStartCell
    });
}

fn fire_select(
    _: On<Fire<Select>>,
    mut commands: Commands,
    ground_plain: Res<State<GroundPlain>>,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    s_start: Single<&Transform, With<MultiSelectStartCell>>,
    s_end: Option<Single<Entity, With<MultiSelectEndCell>>>,
    q_selected_cells: Query<Entity, (With<Cell>, With<Selected>)>,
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

    if let Some(end) = s_end {
        commands.entity(*end).despawn();
    }

    if cell != s_start.translation {
        for selected_cell in q_selected_cells.iter() {
            commands.entity(selected_cell).remove::<Selected>();
        }
    }

    commands.spawn_scene(bsn! {
        Name("Multi Select Ending Cell")
        Transform {
            translation: {cell},
        }
        MultiSelectEndCell
    });
}

fn complete_select(
    _: On<Complete<Select>>,
    mut commands: Commands,
    s_start: Single<(Entity, &Transform), With<MultiSelectStartCell>>,
    s_end: Single<(Entity, &Transform), With<MultiSelectEndCell>>,
) {
    let start = s_start.1.translation.as_ivec3();
    let end = s_end.1.translation.as_ivec3();

    commands.trigger(SelectArea { start, end });

    commands.entity(s_start.0).despawn();
    commands.entity(s_end.0).despawn();
}
