use crate::build_mode::BuildMode;
use crate::cell::{Cell, CycleModule, Module, ModuleIndex, ModuleScene, Modules};
use crate::flycam::FlyCam;
use crate::multi_select::{
    MultiSelect, MultiSelectBetweenCell, MultiSelectEndCell, MultiSelectStartCell,
};
use crate::preview::{Preview, SelectedBuildPreview};
use crate::select_mode::{SelectMode, Selected};
use crate::single_select::SingleSelect;
use crate::utils::select_cell_physics;
use crate::world::{GroundPlain, MainCamera};
use avian3d::prelude::{Collider, SpatialQuery};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_enhanced_input::prelude::*;
use enum_iterator::Sequence;
use std::collections::HashMap;
use bevy::dev_tools::states::log_transitions;
use wfc::prelude::{WFCInputTile, WFCTileTransformAxis3D};
use crate::ui::EguiPointer;

pub fn plugin(app: &mut App) {
    app.add_input_context::<GeneralControls>()
        .init_resource::<HoveringCell>()
        .init_state::<ControlMode>()
        .init_state::<SelectType>()
        .add_observer(start_enter_select_mode)
        .add_observer(start_enter_build_mode)
        .add_observer(add_general_controls)
        .add_observer(remove_select_mode)
        .add_observer(start_fly_cam)
        .add_observer(complete_fly_cam)
        .add_observer(start_multi_select)
        .add_observer(complete_multi_select)
        .add_observer(set_ground_plain)
        .add_observer(fire_zoom)
        .add_observer(on_select_cell)
        .add_observer(on_spawn_anything_cell)
        .add_observer(on_spawn_modules_cell)
        .add_systems(Update, log_transitions::<ControlMode>)
        .add_systems(OnEnter(ControlMode::Select), enter_select_mode)
        .add_systems(OnEnter(ControlMode::Build), enter_build_mode)
        .add_systems(OnEnter(SelectType::Multi), enter_multi_select)
        .add_systems(OnEnter(SelectType::Single), enter_single_select)
        .add_systems(
            Update,
            (
                (update_hovering_cell, mark_hovered_cells).chain(),
                mark_selected_cells,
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
pub struct SelectCell(pub IVec3);

#[derive(Event)]
pub struct SpawnAnythingCell {
    pub cell: IVec3,
    pub selected: bool,
}

#[derive(Event)]
pub struct SpawnModulesCell {
    pub modules: Modules,
    pub cell: IVec3,
    pub selected: bool,
}

#[derive(Resource, Default)]
pub struct HoveringCell(pub Option<IVec3>);

#[derive(Component, Default, Clone)]
#[require(
    FlyCam,
    ContextActivity::<FlyCam>::INACTIVE,
    SingleSelect,
    SelectMode,
)]
pub struct GeneralControls;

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

fn add_general_controls(event: On<Add, GeneralControls>, mut commands: Commands) {
    commands.entity(event.entity).insert(actions!(
        GeneralControls[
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

fn remove_general_controls(event: On<Remove, GeneralControls>, mut commands: Commands) {
    commands
        .entity(event.entity)
        .despawn_related::<Actions<GeneralControls>>();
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

fn enter_select_mode(
    s_general_controls: Single<Entity, With<GeneralControls>>,
    mut commands: Commands,
) {
    commands
        .entity(*s_general_controls)
        .remove_with_requires::<BuildMode>()
        .insert(SelectMode);
}

fn enter_build_mode(
    s_general_controls: Single<Entity, With<GeneralControls>>,
    mut commands: Commands,
) {
    commands
        .entity(*s_general_controls)
        .remove_with_requires::<SelectMode>()
        .insert(BuildMode);
}

fn remove_select_mode(event: On<Remove, SelectMode>, mut commands: Commands) {
    commands
        .entity(event.entity)
        .despawn_related::<Actions<SelectMode>>();
}

fn start_fly_cam(event: On<Start<ToggleFlyCam>>, mut commands: Commands) {
    commands
        .entity(event.context)
        .insert(ContextActivity::<FlyCam>::ACTIVE);
}

fn complete_fly_cam(event: On<Complete<ToggleFlyCam>>, mut commands: Commands) {
    commands
        .entity(event.context)
        .insert(ContextActivity::<FlyCam>::INACTIVE);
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

fn enter_multi_select(
    s_general_controls: Single<Entity, With<GeneralControls>>,
    mut commands: Commands,
) {
    commands
        .entity(*s_general_controls)
        .insert((MultiSelect, ContextActivity::<SingleSelect>::INACTIVE));
}

fn enter_single_select(
    s_general_controls: Single<Entity, With<GeneralControls>>,
    mut commands: Commands,
) {
    commands
        .entity(*s_general_controls)
        .insert(ContextActivity::<SingleSelect>::ACTIVE)
        .remove_with_requires::<MultiSelect>();
}

fn set_ground_plain(
    event: On<Start<SetGroundPlain>>,
    mut next_ground_plain: ResMut<NextState<GroundPlain>>,
) {
    next_ground_plain.set(GroundPlain::from(event.value));
}

fn fire_zoom(
    event: On<Fire<Zoom>>,
    s_camera: Single<&Transform, With<MainCamera>>,
    mut s_camera_pivot: Single<&mut Transform, (With<GeneralControls>, Without<MainCamera>)>,
) {
    s_camera_pivot.translation += s_camera.forward() * event.value;
}

fn update_hovering_cell(
    spatial_query: SpatialQuery,
    egui_pointer: Res<EguiPointer>,
    mut hovering_cell: ResMut<HoveringCell>,
    ground_plain: Res<State<GroundPlain>>,
    mode: Res<State<ControlMode>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    q_targets: Query<&GlobalTransform, With<Collider>>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    hovering_cell.0 = select_cell_physics(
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

fn mark_hovered_cells(
    mut gizmos: Gizmos,
    hovering_cell: Res<HoveringCell>,
    q_area_selection: Query<
        (),
        Or<(
            With<MultiSelectStartCell>,
            With<MultiSelectBetweenCell>,
            With<MultiSelectEndCell>,
        )>,
    >,
) {
    if !q_area_selection.is_empty() {
        return;
    }

    let Some(hovering_cell) = hovering_cell.0 else {
        return;
    };

    gizmos.cube(
        Transform::from_translation(hovering_cell.as_vec3() + Vec3::ONE / 2.),
        Color::srgb(0.5, 0.5, 0.5),
    );
}

fn mark_selected_cells(
    mut gizmos: Gizmos,
    q_selected_cells: Query<&Transform, (With<Cell>, With<Selected>)>,
) {
    for transform in q_selected_cells.iter() {
        gizmos.cube(
            Transform::from_translation(transform.translation + Vec3::ONE / 2.),
            Color::BLACK,
        );
    }
}

fn on_select_cell(
    event: On<SelectCell>,
    mut commands: Commands,
    mode: Res<State<ControlMode>>,
    q_previews: Query<&Preview, With<SelectedBuildPreview>>,
    q_selectables: Query<(Entity, &Transform), With<Cell>>,
) {
    match **mode {
        ControlMode::Select => {
            let selected_module = q_selectables
                .iter()
                .find(|(_, transform)| transform.translation.as_ivec3() == event.0);
            let Some((entity, _)) = selected_module else {
                return;
            };
            commands.entity(entity).insert(Selected);
        }
        ControlMode::Build => {
            let selected_cell = q_selectables
                .iter()
                .find(|(_, transform)| transform.translation.as_ivec3() == event.0);

            if let Some((entity, _)) = selected_cell {
                commands.entity(entity).despawn()
            };

            if q_previews.is_empty() {
                commands.trigger(SpawnAnythingCell {
                    cell: event.0,
                    selected: false,
                });

                return;
            };

            let modules = Modules(
                q_previews
                    .iter()
                    .cloned()
                    .map(|Preview { module, scene, .. }| (module.0, Module::new(scene, module.1)))
                    .collect(),
            );

            commands.trigger(SpawnModulesCell {
                cell: event.0,
                selected: false,
                modules,
            })
        }
    };
}

fn on_spawn_modules_cell(event: On<SpawnModulesCell>, mut commands: Commands) {
    let selected = event.selected.then(|| bsn! {Selected});
    commands
        .spawn_scene(bsn! {
                    Name("Module")
                    Transform {
                        translation: {event.cell.as_vec3()},
                    }
                    {selected}
                    Visibility
                    Cell
                    ModuleIndex
                    CycleModule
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

fn on_spawn_anything_cell(event: On<SpawnAnythingCell>, mut commands: Commands) {
    let selected = event.selected.then(|| bsn! {Selected});
    commands.spawn_scene(bsn! {
        Name("Module")
        Transform {
            translation: {event.cell.as_vec3()},
        }
        {selected}
        Visibility
        Cell
        WFCInputTile<WFCTileTransformAxis3D>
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
