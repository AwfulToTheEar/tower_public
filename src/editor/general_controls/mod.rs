use crate::cell::{Cell, CycleModule, Module, ModuleIndex, ModuleScene, Modules};
use crate::preview::{Preview, SelectedBuildPreview};
use crate::ui::EguiPointer;
use crate::utils::select_cell_physics;
use crate::world::{GroundPlain, MainCamera};
use avian3d::prelude::{Collider, LinearVelocity, RigidBody, SpatialQuery};
use bevy::dev_tools::states::log_transitions;
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;
use enum_iterator::Sequence;
use std::fmt::Debug;
use std::hash::Hash;
use std::marker::PhantomData;
use wfc::prelude::{WFCInputTile, WFCTileTransformAxis3D};

mod build_mode;
mod flycam;
mod multi_select;
mod multi_select_2d;
mod multi_select_3d;
mod select_mode;
mod single_select;

pub use build_mode::*;
pub use flycam::*;
pub use multi_select::*;
pub use multi_select_2d::*;
pub use multi_select_3d::*;
pub use select_mode::*;
pub use single_select::*;
use crate::EditorTileType;

pub fn plugin_general(app: &mut App) {
    app.add_plugins((
        multi_select::plugin_general,
        select_mode::plugin_general,
    ))
    .init_state::<ControlMode>()
    .init_state::<SelectType>()
    .add_observer(start_enter_select_mode)
    .add_observer(start_enter_build_mode)
    .add_observer(remove_select_mode)
    .add_observer(start_multi_select)
    .add_observer(complete_multi_select)
    .add_observer(set_ground_plain);
}

pub fn plugin<M>(app: &mut App)
where
    M: Send + Sync + 'static + Eq + PartialEq + Clone + Copy + Hash + Debug + Default + Unpin,
{
    app.add_plugins((
        flycam::plugin::<M>,
        build_mode::plugin::<M>,
        multi_select::plugin::<M>,
        single_select::plugin::<M>,
        multi_select_2d::plugin::<M>,
        multi_select_3d::plugin::<M>,
        select_mode::plugin::<M>,
    ))
    .add_input_context::<GeneralControls<M>>()
    .init_resource::<HoveringCell<M>>()
    .add_observer(start_fly_cam::<M>)
    .add_observer(complete_fly_cam::<M>)
    .add_observer(add_general_controls::<M>)
    .add_observer(remove_general_controls::<M>)
    .add_observer(fire_zoom::<M>)
    .add_observer(on_select_cell::<M>)
    .add_observer(on_spawn_anything_cell::<M>)
    .add_observer(on_spawn_modules_cell::<M>)
    .add_systems(OnEnter(ControlMode::Select), enter_select_mode::<M>)
    .add_systems(OnEnter(ControlMode::Build), enter_build_mode::<M>)
    .add_systems(OnEnter(SelectType::Multi), enter_multi_select::<M>)
    .add_systems(OnEnter(SelectType::Single), enter_single_select::<M>)
    .add_systems(
        Update,
        (
            (update_hovering_cell::<M>, mark_hovered_cells::<M>).chain(),
            mark_selected_cells::<M>,
        ),
    );
}

#[derive(InputAction)]
#[action_output(bool)]
struct EnterSelectMode;

#[derive(InputAction)]
#[action_output(bool)]
struct EnterBuildMode;

#[derive(InputAction)]
#[action_output(bool)]
struct ToggleFlyCam;

#[derive(InputAction)]
#[action_output(bool)]
struct ToggleMultiSelect;

#[derive(InputAction)]
#[action_output(Vec3)]
struct SetGroundPlain;

#[derive(InputAction)]
#[action_output(f32)]
struct Zoom;

#[derive(Event)]
pub struct SelectCell<M> {
    phantom: PhantomData<M>,
    pub cell: IVec3,
}

impl<M> From<IVec3> for SelectCell<M> {
    fn from(cell: IVec3) -> Self {
        Self {
            phantom: PhantomData,
            cell,
        }
    }
}

#[derive(Event)]
pub struct SpawnAnythingCell<M> {
    phantom: PhantomData<M>,
    pub cell: IVec3,
    pub selected: bool,
}

impl<M> SpawnAnythingCell<M> {
    pub fn new(cell: IVec3, selected: bool) -> Self {
        Self {
            phantom: PhantomData,
            cell,
            selected,
        }
    }
}

#[derive(Event)]
pub struct SpawnModulesCell<M> {
    phantom: PhantomData<M>,
    pub modules: Modules,
    pub cell: IVec3,
    pub selected: bool,
}

impl<M> SpawnModulesCell<M> {
    pub fn new(modules: Modules, cell: IVec3, selected: bool) -> Self {
        Self {
            phantom: PhantomData,
            modules,
            cell,
            selected,
        }
    }
}

#[derive(Resource, Default)]
pub struct HoveringCell<M> {
    phantom: PhantomData<M>,
    pub cell: Option<IVec3>,
}

#[derive(SceneComponent, Default, Clone)]
#[require(
    FlyCam<M>,
    ContextActivity::<FlyCam<M>>::INACTIVE,
    SingleSelect<M>,
    SelectMode,
)]
#[scene(GeneralControlsProps)]
pub struct GeneralControls<M: Send + Sync + 'static + Default + Unpin + Clone>(PhantomData<M>);

#[derive(Default)]
pub struct GeneralControlsProps {
    pub camera_transform: Transform,
}

impl<M: Send + Sync + 'static + Default + Unpin + Clone> GeneralControls<M> {
    pub fn scene(props: GeneralControlsProps) -> impl Scene {
        bsn! {
            Name("General Controls")
            template_value(RigidBody::Kinematic)
            LinearVelocity(Vec3::ZERO)
            Visibility
            Transform {
                translation: {props.camera_transform.translation},
            }
            Children [
                Transform {
                    rotation: {props.camera_transform.rotation},
                }
                @MainCamera<M> {
                    @size: UVec2::new(1280, 720),
                }
            ]
        }
    }
}

#[derive(States, Eq, PartialEq, Clone, Copy, Debug, Hash, Default, Sequence)]
pub enum ControlMode {
    #[default]
    Select,
    Build,
}

impl ControlMode {
    pub fn should_select_hit_cell(&self) -> bool {
        match self {
            ControlMode::Select => true,
            ControlMode::Build => false,
        }
    }
}

#[derive(States, Eq, PartialEq, Clone, Copy, Hash, Debug, Default, Sequence)]
pub enum SelectType {
    #[default]
    Single,
    Multi,
}

fn add_general_controls<M: Send + Sync + 'static + Default + Unpin + Clone>(
    event: On<Add, GeneralControls<M>>,
    mut commands: Commands,
) {
    commands.entity(event.entity).insert(actions!(
        GeneralControls::<M>[
            (Action::<EnterSelectMode>::new(), bindings!(KeyCode::Escape)),
            (Action::<EnterBuildMode>::new(), bindings!(KeyCode::KeyB)),
            (Action::<ToggleMultiSelect>::new(), bindings!(KeyCode::ShiftLeft, KeyCode::ShiftRight)),
            (Action::<ToggleFlyCam>::new(), bindings!(MouseButton::Right)),
            (Action::<SetGroundPlain>::new(), bindings![
                (KeyCode::KeyY, SwizzleAxis::YXZ),
                (KeyCode::KeyX, Negate::all()),
                (KeyCode::KeyZ, SwizzleAxis::ZYX, Negate::all()),
            ]),
            (
                Action::<Zoom>::new(),
                Bindings::spawn((
                    Spawn((Binding::mouse_wheel(), SwizzleAxis::YXZ)),
                )),
            )
        ]
    ));
}

fn remove_general_controls<M: Send + Sync + 'static + Default + Unpin + Clone>(
    event: On<Remove, GeneralControls<M>>,
    mut commands: Commands,
) {
    commands
        .entity(event.entity)
        .despawn_related::<Actions<GeneralControls<M>>>();
}

fn start_enter_select_mode(
    _: On<Start<EnterSelectMode>>,
    mut next_mode: ResMut<NextState<ControlMode>>,
) {
    next_mode.set(ControlMode::Select);
}

fn start_enter_build_mode(
    _: On<Start<EnterBuildMode>>,
    mut next_mode: ResMut<NextState<ControlMode>>,
) {
    next_mode.set(ControlMode::Build);
}

fn enter_select_mode<M: Send + Sync + 'static + Default + Unpin + Clone>(
    s_general_controls: Single<Entity, With<GeneralControls<M>>>,
    mut commands: Commands,
) {
    commands
        .entity(*s_general_controls)
        .remove_with_requires::<BuildMode<M>>()
        .insert(SelectMode);
}

fn enter_build_mode<M: Send + Sync + 'static + Default + Unpin + Clone>(
    s_general_controls: Single<Entity, With<GeneralControls<M>>>,
    mut commands: Commands,
) {
    commands
        .entity(*s_general_controls)
        .remove_with_requires::<SelectMode>()
        .insert(BuildMode::<M>::default());
}

fn remove_select_mode(event: On<Remove, SelectMode>, mut commands: Commands) {
    commands
        .entity(event.entity)
        .despawn_related::<Actions<SelectMode>>();
}

fn start_fly_cam<M: Send + Sync + 'static>(event: On<Start<ToggleFlyCam>>, mut commands: Commands) {
    commands
        .entity(event.context)
        .insert(ContextActivity::<FlyCam<M>>::ACTIVE);
}

fn complete_fly_cam<M: Send + Sync + 'static>(
    event: On<Complete<ToggleFlyCam>>,
    mut commands: Commands,
) {
    commands
        .entity(event.context)
        .insert(ContextActivity::<FlyCam<M>>::INACTIVE);
}

fn start_multi_select(
    _: On<Start<ToggleMultiSelect>>,
    mut next_select_type: ResMut<NextState<SelectType>>,
) {
    next_select_type.set(SelectType::Multi);
}

fn complete_multi_select(
    _: On<Complete<ToggleMultiSelect>>,
    mut next_select_type: ResMut<NextState<SelectType>>,
) {
    next_select_type.set(SelectType::Single);
}

fn enter_multi_select<M: Send + Sync + 'static + Default + Unpin + Clone>(
    s_general_controls: Single<Entity, With<GeneralControls<M>>>,
    mut commands: Commands,
) {
    commands.entity(*s_general_controls).insert((
        MultiSelect::<M>::default(),
        ContextActivity::<SingleSelect<M>>::INACTIVE,
    ));
}

fn enter_single_select<M: Send + Sync + 'static + Default + Unpin + Clone>(
    s_general_controls: Single<Entity, With<GeneralControls<M>>>,
    mut commands: Commands,
) {
    commands
        .entity(*s_general_controls)
        .insert(ContextActivity::<SingleSelect<M>>::ACTIVE)
        .remove_with_requires::<MultiSelect<M>>();
}

fn set_ground_plain(
    event: On<Start<SetGroundPlain>>,
    mut next_ground_plain: ResMut<NextState<GroundPlain>>,
) {
    next_ground_plain.set(GroundPlain::from(event.value));
}

fn fire_zoom<M: Send + Sync + 'static + Default + Unpin + Clone>(
    event: On<Fire<Zoom>>,
    s_camera: Single<&Transform, With<MainCamera<M>>>,
    mut s_camera_pivot: Single<&mut Transform, (With<GeneralControls<M>>, Without<MainCamera<M>>)>,
) {
    s_camera_pivot.translation += s_camera.forward() * event.value;
}

fn update_hovering_cell<M: Send + Sync + 'static + Unpin>(
    spatial_query: SpatialQuery,
    egui_pointer: Res<EguiPointer<M>>,
    mut hovering_cell: ResMut<HoveringCell<M>>,
    ground_plain: Res<State<GroundPlain>>,
    mode: Res<State<ControlMode>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera<M>>>,
    q_targets: Query<&GlobalTransform, With<Collider>>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    hovering_cell.cell = select_cell_physics(
        spatial_query,
        q_targets,
        camera,
        global_transform,
        egui_pointer.position,
        **ground_plain,
        0,
        mode.should_select_hit_cell(),
    )
    .map(|vec3| vec3.as_ivec3());
}

fn mark_hovered_cells<M: Send + Sync + 'static>(
    mut gizmos: Gizmos,
    hovering_cell: Res<HoveringCell<M>>,
    q_area_selection: Query<
        (),
        Or<(
            With<MultiSelectStartCell<M>>,
            With<MultiSelectBetweenCell<M>>,
            With<MultiSelectEndCell<M>>,
        )>,
    >,
) {
    if !q_area_selection.is_empty() {
        return;
    }

    let Some(hovering_cell) = hovering_cell.cell else {
        return;
    };

    gizmos.cube(
        Transform::from_translation(hovering_cell.as_vec3() + Vec3::ONE / 2.),
        Color::srgb(0.5, 0.5, 0.5),
    );
}

fn mark_selected_cells<M: Send + Sync + 'static>(
    mut gizmos: Gizmos,
    q_selected_cells: Query<&Transform, (With<Cell<M>>, With<Selected>)>,
) {
    for transform in q_selected_cells.iter() {
        gizmos.cube(
            Transform::from_translation(transform.translation + Vec3::ONE / 2.),
            Color::BLACK,
        );
    }
}

fn on_select_cell<M: Send + Sync + 'static>(
    event: On<SelectCell<M>>,
    mut commands: Commands,
    mode: Res<State<ControlMode>>,
    q_previews: Query<&Preview, With<SelectedBuildPreview>>,
    q_selectables: Query<(Entity, &Transform), With<Cell<M>>>,
) {
    match **mode {
        ControlMode::Select => {
            let selected_module = q_selectables
                .iter()
                .find(|(_, transform)| transform.translation.as_ivec3() == event.cell);
            let Some((entity, _)) = selected_module else {
                return;
            };
            commands.entity(entity).insert(Selected);
        }
        ControlMode::Build => {
            let selected_cell = q_selectables
                .iter()
                .find(|(_, transform)| transform.translation.as_ivec3() == event.cell);

            if let Some((entity, _)) = selected_cell {
                commands.entity(entity).despawn()
            };

            if q_previews.is_empty() {
                commands.trigger(SpawnAnythingCell::<M>::new(event.cell, false));

                return;
            };

            let modules = Modules(
                q_previews
                    .iter()
                    .cloned()
                    .map(|Preview { model: module, scene, .. }| (module.0, Module::new(scene, module.1)))
                    .collect(),
            );

            commands.trigger(SpawnModulesCell::<M>::new(modules, event.cell, false));
        }
    };
}

fn on_spawn_modules_cell<M: Send + Sync + 'static + Clone + Default + Unpin>(
    event: On<SpawnModulesCell<M>>,
    mut commands: Commands,
) {
    let selected = event.selected.then(|| bsn! {Selected});
    commands
        .spawn_scene(bsn! {
            Name("Module")
            Transform {
                translation: {event.cell.as_vec3()},
            }
            {selected}
            Visibility
            Cell<M>
            ModuleIndex
            //CycleModule
            Children [
                Transform {
                    translation: {Vec3::ONE / 2.},
                }
                Collider::from(Cuboid::new(1.,1.,1.)),
                ModuleScene
                Transform {
                    translation: {(Vec3::ONE - Vec3::Y) / 2.},
                }
            ]
        })
        .insert(event.modules.clone());
}

fn on_spawn_anything_cell<M: Send + Sync + 'static + Clone + Default + Unpin>(
    event: On<SpawnAnythingCell<M>>,
    mut commands: Commands,
) {
    let selected = event.selected.then(|| bsn! {Selected});
    commands.spawn_scene(bsn! {
        Name("Module")
        Transform {
            translation: {event.cell.as_vec3()},
        }
        {selected}
        Visibility
        Cell<M>
        WFCInputTile<WFCTileTransformAxis3D, EditorTileType>
        Children [
            Transform {
                translation: {Vec3::ONE / 2.},
            }
            Collider::from(Cuboid::new(1.,1.,1.))
            Mesh3d(asset_value(Cuboid::new(1., 1., 1.)))
            MeshMaterial3d<StandardMaterial>(asset_value(StandardMaterial::from(Color::BLACK)))
        ]
    });
}
