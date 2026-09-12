use crate::cell::Cell;
use crate::general_controls::{
    ControlMode, MultiSelectEndCell, MultiSelectStartCell, SelectArea, Selected,
};
use crate::ui::EguiPointer;
use crate::utils::{select_cell, select_cell_physics};
use crate::world::{GroundPlain, MainCamera};
use avian3d::prelude::{Collider, SpatialQuery};
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;
use std::marker::PhantomData;

pub fn plugin<M: Send + Sync + 'static + Clone + Default + Unpin>(app: &mut App) {
    app.add_input_context::<MultiSelect2D<M>>()
        .add_observer(add_multi_select_2d::<M>)
        .add_observer(remove_multi_select_2d::<M>)
        .add_observer(start_select::<M>)
        .add_observer(fire_select::<M>)
        .add_observer(complete_select::<M>);
}

#[derive(InputAction)]
#[action_output(bool)]
struct Select;

#[derive(Component, Default, Clone)]
pub struct MultiSelect2D<M>(PhantomData<M>);

fn add_multi_select_2d<M: Send + Sync + 'static + Unpin>(
    event: On<Add, MultiSelect2D<M>>,
    mut commands: Commands,
) {
    commands.entity(event.entity).insert(actions!(
        MultiSelect2D<M>[
            (Action::<Select>::new(), bindings!(MouseButton::Left)),
        ]
    ));
}

fn remove_multi_select_2d<M: Send + Sync + 'static>(
    event: On<Remove, MultiSelect2D<M>>,
    mut commands: Commands,
) {
    commands
        .entity(event.entity)
        .despawn_related::<Actions<MultiSelect2D<M>>>();
}

fn start_select<M: Send + Sync + 'static + Clone + Default + Unpin>(
    _: On<Start<Select>>,
    mut commands: Commands,
    spatial_query: SpatialQuery,
    egui_pointer: Res<EguiPointer<M>>,
    ground_plain: Res<State<GroundPlain>>,
    mode: Res<State<ControlMode>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera<M>>>,
    q_targets: Query<&GlobalTransform, With<Collider>>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cell) = select_cell_physics(
        spatial_query,
        q_targets,
        camera,
        global_transform,
        egui_pointer.position,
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
        MultiSelectStartCell<M>
    });
}

fn fire_select<M: Send + Sync + 'static + Clone + Default + Unpin>(
    _: On<Fire<Select>>,
    mut commands: Commands,
    egui_pointer: Res<EguiPointer<M>>,
    ground_plain: Res<State<GroundPlain>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera<M>>>,
    s_start: Single<&Transform, With<MultiSelectStartCell<M>>>,
    s_end: Option<Single<Entity, With<MultiSelectEndCell<M>>>>,
    q_selected_cells: Query<Entity, (With<Cell<M>>, With<Selected>)>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let distance_to_ground =
        (s_start.translation * ground_plain.normal().abs()).element_sum() as i32;

    let Some(cell) = select_cell(
        camera,
        global_transform,
        egui_pointer.position,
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
        MultiSelectEndCell<M>
    });
}

fn complete_select<M: Send + Sync + 'static>(
    _: On<Complete<Select>>,
    mut commands: Commands,
    s_start: Single<(Entity, &Transform), With<MultiSelectStartCell<M>>>,
    s_end: Single<(Entity, &Transform), With<MultiSelectEndCell<M>>>,
) {
    let start = s_start.1.translation.as_ivec3();
    let end = s_end.1.translation.as_ivec3();

    commands.trigger(SelectArea { start, end });

    commands.entity(s_start.0).despawn();
    commands.entity(s_end.0).despawn();
}
