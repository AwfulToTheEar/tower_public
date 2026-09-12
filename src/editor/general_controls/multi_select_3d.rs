use crate::general_controls::{
    ControlMode, MultiSelectBetweenCell, MultiSelectEndCell, MultiSelectStartCell, MultiSelectType,
    SelectArea, Selected,
};
use crate::ui::EguiPointer;
use crate::utils::{select_cell, select_cell_locked, select_cell_physics};
use crate::world::{GroundPlain, MainCamera};
use avian3d::prelude::{Collider, SpatialQuery};
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;
use std::fmt::Debug;
use std::hash::Hash;
use std::marker::PhantomData;

pub fn plugin<M>(app: &mut App)
where
    M: Send + Sync + 'static + Eq + PartialEq + Clone + Copy + Hash + Debug + Default + Unpin,
{
    app.add_input_context::<MultiSelect3D<M>>()
        .add_observer(add_multi_select_3d::<M>)
        .add_observer(remove_multi_select_3d::<M>)
        .add_sub_state::<MultiSelect3DState<M>>()
        .add_observer(start_select::<M>)
        .add_observer(
            complete_select_between::<M>.run_if(in_state(MultiSelect3DState::<M>::Between)),
        )
        .add_observer(complete_select_end::<M>.run_if(in_state(MultiSelect3DState::<M>::End)))
        .add_systems(OnEnter(MultiSelect3DState::<M>::NONE), || {
            panic!("Illegal state: MultiSelect3DState::_None")
        })
        .add_systems(
            OnEnter(MultiSelect3DState::<M>::Start),
            enter_select_start::<M>,
        )
        .add_systems(
            OnEnter(MultiSelect3DState::<M>::Between),
            enter_select_between::<M>,
        )
        .add_systems(OnEnter(MultiSelect3DState::<M>::End), enter_select_end::<M>)
        .add_systems(
            Update,
            (
                in_start_select::<M>.run_if(in_state(MultiSelect3DState::<M>::Start)),
                in_between_select::<M>.run_if(in_state(MultiSelect3DState::<M>::Between)),
                in_end_select::<M>.run_if(in_state(MultiSelect3DState::<M>::End)),
            ),
        );
}

#[derive(InputAction)]
#[action_output(bool)]
struct Select;

#[derive(SubStates, Eq, PartialEq, Clone, Copy, Hash, Debug, Default)]
#[source(MultiSelectType = MultiSelectType::Multi3D)]
pub enum MultiSelect3DState<M>
where
    M: Send + Sync + 'static + Eq + PartialEq + Clone + Copy + Hash + Debug + Default,
{
    _None(PhantomData<M>),
    #[default]
    Unset,
    Start,
    Between,
    End,
}

impl<M> MultiSelect3DState<M>
where
    M: Send + Sync + 'static + Eq + PartialEq + Clone + Copy + Hash + Debug + Default,
{
    const NONE: Self = Self::_None(PhantomData);
}

#[derive(Component, Default, Clone)]
pub struct MultiSelect3D<M>(PhantomData<M>);

fn add_multi_select_3d<M: Send + Sync + 'static + Unpin>(
    event: On<Add, MultiSelect3D<M>>,
    mut commands: Commands,
) {
    commands.entity(event.entity).insert(actions!(
        MultiSelect3D<M>[
            (Action::<Select>::new(), bindings!(MouseButton::Left)),
        ]
    ));
}

fn remove_multi_select_3d<M: Send + Sync + 'static>(
    event: On<Remove, MultiSelect3D<M>>,
    mut commands: Commands,
) {
    commands
        .entity(event.entity)
        .despawn_related::<Actions<MultiSelect3D<M>>>();
}

fn start_select<M>(
    _: On<Start<Select>>,
    state: Res<State<MultiSelect3DState<M>>>,
    mut next_state: ResMut<NextState<MultiSelect3DState<M>>>,
) where
    M: Send + Sync + 'static + Eq + PartialEq + Clone + Copy + Hash + Debug + Default,
{
    match **state {
        MultiSelect3DState::<M>::_None(_) => panic!("Illegal state: MultiSelect3DState::_None"),
        MultiSelect3DState::<M>::Unset => next_state.set(MultiSelect3DState::Start),
        MultiSelect3DState::<M>::Start => next_state.set(MultiSelect3DState::Between),
        MultiSelect3DState::<M>::Between => next_state.set(MultiSelect3DState::End),
        MultiSelect3DState::<M>::End => {}
    }
}

fn enter_select_start<M: Send + Sync + 'static + Clone + Default + Unpin>(
    mut commands: Commands,
    spatial_query: SpatialQuery,
    egui_pointer: Res<EguiPointer<M>>,
    ground_plain: Res<State<GroundPlain>>,
    mode: Res<State<ControlMode>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera<M>>>,
    s_start: Option<Single<&mut Transform, With<MultiSelectStartCell<M>>>>,
    q_selected_cells: Query<Entity, With<Selected>>,
    q_targets: Query<&GlobalTransform, With<Collider>>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    for selected_cell in q_selected_cells.iter() {
        commands.entity(selected_cell).remove::<Selected>();
    }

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

    let Some(mut start) = s_start else {
        commands.spawn_scene(bsn! {
            Name("Multi Select Start Cell")
            Transform {
                translation: {cell},
            }
            MultiSelectStartCell<M>
        });
        return;
    };

    start.translation = cell;
}

fn enter_select_between<M: Send + Sync + 'static + Clone + Default + Unpin>(
    mut commands: Commands,
    egui_pointer: Res<EguiPointer<M>>,
    ground_plain: Res<State<GroundPlain>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera<M>>>,
    s_start: Single<&Transform, With<MultiSelectStartCell<M>>>,
    s_between: Option<
        Single<
            &mut Transform,
            (
                With<MultiSelectBetweenCell<M>>,
                Without<MultiSelectStartCell<M>>,
            ),
        >,
    >,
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

    let Some(mut between) = s_between else {
        commands.spawn_scene(bsn! {
            Name("Multi Select Between Cell")
            Transform {
                translation: {cell},
            }
            MultiSelectBetweenCell<M>
        });
        return;
    };

    between.translation = cell;
}

fn enter_select_end<M: Send + Sync + 'static + Clone + Default + Unpin>(
    mut commands: Commands,
    egui_pointer: Res<EguiPointer<M>>,
    ground_plain: Res<State<GroundPlain>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera<M>>>,
    s_between: Single<&Transform, With<MultiSelectBetweenCell<M>>>,
    s_end: Option<
        Single<
            &mut Transform,
            (
                With<MultiSelectEndCell<M>>,
                Without<MultiSelectBetweenCell<M>>,
            ),
        >,
    >,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cell) = select_cell_locked(
        camera,
        global_transform,
        egui_pointer.position,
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
            MultiSelectEndCell<M>
        });
        return;
    };

    end.translation = cell;
}

fn in_start_select<M>(
    spatial_query: SpatialQuery,
    egui_pointer: Res<EguiPointer<M>>,
    ground_plain: Res<State<GroundPlain>>,
    mode: Res<State<ControlMode>>,
    mut next_state: ResMut<NextState<MultiSelect3DState<M>>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera<M>>>,
    s_start: Single<&Transform, With<MultiSelectStartCell<M>>>,
    q_targets: Query<&GlobalTransform, With<Collider>>,
) where
    M: Send + Sync + 'static + Eq + PartialEq + Clone + Copy + Hash + Debug + Default + Unpin,
{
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

    if s_start.translation == cell {
        return;
    }

    next_state.set(MultiSelect3DState::Between);
    return;
}

fn in_between_select<M: Send + Sync + 'static + Unpin>(
    egui_pointer: Res<EguiPointer<M>>,
    ground_plain: Res<State<GroundPlain>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera<M>>>,
    s_start: Single<&Transform, With<MultiSelectStartCell<M>>>,
    s_between: Single<
        (&mut Transform, &MultiSelectBetweenCell<M>),
        Without<MultiSelectStartCell<M>>,
    >,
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

    let (mut between_transform, between_cell) = s_between.into_inner();

    if s_start.translation == cell {
        return;
    }

    between_transform.translation = cell;
    return;
}

fn in_end_select<M: Send + Sync + 'static + Unpin>(
    egui_pointer: Res<EguiPointer<M>>,
    ground_plain: Res<State<GroundPlain>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera<M>>>,
    s_between: Single<&Transform, With<MultiSelectBetweenCell<M>>>,
    mut s_end: Single<
        &mut Transform,
        (
            With<MultiSelectEndCell<M>>,
            Without<MultiSelectBetweenCell<M>>,
        ),
    >,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cell) = select_cell_locked(
        camera,
        global_transform,
        egui_pointer.position,
        **ground_plain,
        s_between.translation,
    ) else {
        return;
    };

    s_end.translation = cell;
}

fn complete_select_between<M>(
    _: On<Complete<Select>>,
    mut next_state: ResMut<NextState<MultiSelect3DState<M>>>,
) where
    M: Send + Sync + 'static + Eq + PartialEq + Clone + Copy + Hash + Debug + Default,
{
    next_state.set(MultiSelect3DState::End);
}

fn complete_select_end<M>(
    _: On<Complete<Select>>,
    mut commands: Commands,
    mut next_multi_select_state: ResMut<NextState<MultiSelect3DState<M>>>,
    s_start: Single<(Entity, &Transform), With<MultiSelectStartCell<M>>>,
    s_between: Single<Entity, With<MultiSelectBetweenCell<M>>>,
    s_end: Single<(Entity, &Transform), With<MultiSelectEndCell<M>>>,
) where
    M: Send + Sync + 'static + Eq + PartialEq + Clone + Copy + Hash + Debug + Default,
{
    let start = s_start.1.translation.as_ivec3();
    let end = s_end.1.translation.as_ivec3();

    commands.trigger(SelectArea { start, end });

    next_multi_select_state.set(MultiSelect3DState::Unset);
    commands.entity(s_start.0).despawn();
    commands.entity(*s_between).despawn();
    commands.entity(s_end.0).despawn();
}
