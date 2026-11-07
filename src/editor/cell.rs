use crate::assets::ModuleSceneHandles;
use crate::general_controls::{Selected, SpawnAnythingCell, SpawnModulesCell};
use crate::preview::{Preview, SelectedSelectPreview};
use crate::ui::wfc_output_view::WFCOutputViewMarker;
use crate::world::WithRenderLayer;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use std::collections::HashMap;
use std::default::Default;
use std::marker::PhantomData;
use bevy_ghx_proc_gen::proc_gen::generator::model::Model;
use bevy_ghx_proc_gen::proc_gen::generator::socket::SocketsCartesian3D;
use bevy_ghx_proc_gen::proc_gen::ghx_grid::cartesian::coordinates::Cartesian3D;
use wfc::prelude::{
    WFCInputTile, WFCTile, WFCTileState, WFCTileTransformAxis3D, WithWFCType,
};
use crate::EditorTileType;

pub fn plugin_general(app: &mut App) {
    app.configure_sets(
        Update,
        (
            CellSystems::UpdateModulesAndPreviews,
            (CellSystems::CycleModules, CellSystems::SetWFCInputTile),
        )
            .chain(),
    )
    .add_systems(
        Update,
        (
            add_module_on_collapsed_wfc_tile_state,
            tick_module_cycle,
            cycle_modules,
        )
            .chain()
            .in_set(CellSystems::CycleModules),
    );
}
pub fn plugin<M: WithRenderLayer + Send + Sync + 'static>(app: &mut App) {
    app.init_resource::<ModuleCycleInterval>()
        .add_observer(set_cell_render_layer::<M>)
        .add_systems(
            Update,
            (
                (
                    update_modules_on_preview_selection::<M>,
                    update_previews_on_module_selection::<M>,
                )
                    .in_set(CellSystems::UpdateModulesAndPreviews),
                set_module_scene::<M>.after(CellSystems::CycleModules),
                //set_wfc_input_tile::<M>.in_set(CellSystems::SetWFCInputTile),
            )
                .chain(),
        );
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum CellSystems {
    UpdateModulesAndPreviews,
    CycleModules,
    SetWFCInputTile,
}

#[derive(Resource)]
pub struct ModuleCycleInterval(pub Option<Timer>);

impl Default for ModuleCycleInterval {
    fn default() -> Self {
        Self(Some(Timer::from_seconds(1., TimerMode::Repeating)))
    }
}

#[derive(Component, Clone, Default)]
pub struct Cell<M>(PhantomData<M>);

#[derive(Component, Clone, Default)]
pub struct Overwrite;

#[derive(Component, PartialEq, Debug, Clone, Deref, DerefMut)]
pub struct Modules(pub HashMap<EditorTileType, Module>);

#[derive(Component, Default, Clone)]
pub struct ModuleIndex(pub usize);

#[derive(Component, Default, Clone)]
pub struct ModuleScene;

#[derive(Component, Default, Clone)]
pub struct CycleModule;

#[derive(Clone, PartialEq, Debug)]
pub struct Module {
    pub scene: Handle<WorldAsset>,
    pub model: Model<Cartesian3D>,
}

impl Module {
    pub fn new(scene: Handle<WorldAsset>, model: Model<Cartesian3D>) -> Self {
        Self { scene, model }
    }
}

fn tick_module_cycle(time: Res<Time>, mut module_cycle_interval: ResMut<ModuleCycleInterval>) {
    let Some(timer) = module_cycle_interval.0.as_mut() else {
        return;
    };

    timer.tick(time.delta());
}

fn cycle_modules(
    module_cycle_interval: Res<ModuleCycleInterval>,
    mut q_modules: Query<(&mut ModuleIndex, &Modules), With<CycleModule>>,
) {
    let Some(timer) = module_cycle_interval.0.as_ref() else {
        return;
    };

    if !timer.just_finished() {
        return;
    }

    for (mut module_index, modules) in q_modules.iter_mut() {
        if modules.0.is_empty() {
            continue;
        }

        module_index.0 += 1;
        module_index.0 %= modules.0.len();
    }
}

/*fn set_wfc_input_tile<M: Send + Sync + 'static>(
    q_cells: Query<(Entity, &Modules), (With<Cell<M>>, Changed<Modules>)>,
    mut commands: Commands,
) {
    for (entity, modules) in q_cells.iter() {
        commands.entity(entity).insert(WFCInputTile::Something(
            modules
                .0
                .iter()
                .map(|(id, module)| WithWFCType(id.clone(), module.model.clone()))
                .collect::<Vec<_>>()
                .into(),
        ));
    }
}*/

fn set_module_scene<M: Send + Sync + 'static>(
    mut commands: Commands,
    q_cells: Query<
        (&ModuleIndex, &Modules, &Children),
        (With<Cell<M>>, Or<(Changed<ModuleIndex>, Changed<Modules>)>),
    >,
    q_module_scenes: Query<Entity, With<ModuleScene>>,
) {
    for (module_index, modules, children) in q_cells {
        let Some(module_scene_entity) = children
            .iter()
            .find(|child| q_module_scenes.contains(*child))
        else {
            continue;
        };

        if modules.0.is_empty() {
            continue;
        }

        let index = module_index.0 % modules.0.len();
        let module = modules.0.values().nth(index).unwrap();

        commands
            .entity(module_scene_entity)
            .insert(WorldAssetRoot(module.scene.clone()));
    }
}

fn update_modules_on_preview_selection<M: Send + Sync + 'static>(
    mut commands: Commands,
    removed: RemovedComponents<SelectedSelectPreview>,
    changed: Query<(), (With<Preview>, Changed<SelectedSelectPreview>)>,
    q_selected_previews: Query<&Preview, With<SelectedSelectPreview>>,
    mut q_selected_cells: Query<
        (Entity, Option<&mut Modules>, Has<Overwrite>, &Transform),
        (With<Cell<M>>, With<Selected>),
    >,
) {
    if removed.is_empty() && changed.is_empty() {
        return;
    }

    let Some((_, first_modules, _, _)) = q_selected_cells.iter().next() else {
        return;
    };

    if q_selected_cells
        .iter()
        .any(|(_, modules, overwrite, _)| modules != first_modules && !overwrite)
    {
        return;
    }

    for (entity, mut modules, overwrite, transform) in q_selected_cells.iter_mut() {
        if q_selected_previews.is_empty() {
            commands.entity(entity).despawn();
            commands.trigger(SpawnAnythingCell::<M>::new(
                transform.translation.as_ivec3(),
                true,
            ));

            continue;
        }

        let new_modules = Modules(
            q_selected_previews
                .iter()
                .cloned()
                .map(|Preview { model: module, scene, .. }| (module.0, Module::new(scene, module.1)))
                .collect(),
        );

        let Some(modules) = modules.as_mut() else {
            commands.entity(entity).despawn();
            commands.trigger(SpawnModulesCell::<M>::new(
                new_modules,
                transform.translation.as_ivec3(),
                true,
            ));
            continue;
        };

        **modules = new_modules;

        if overwrite {
            commands.entity(entity).remove::<Overwrite>();
        }
    }
}

fn update_previews_on_module_selection<M: Send + Sync + 'static>(
    mut commands: Commands,
    q_selected_cells: Query<Option<&Modules>, (With<Cell<M>>, Changed<Selected>)>,
    q_previews: Query<(Entity, &Preview, Has<SelectedSelectPreview>)>,
) {
    let Some(first_modules) = q_selected_cells.iter().next() else {
        return;
    };

    if q_selected_cells
        .iter()
        .any(|modules| modules != first_modules)
    {
        return;
    }

    for (entity, preview, is_selected) in q_previews.iter() {
        let should_be_selected = first_modules.is_some()
            && first_modules
                .unwrap()
                .0
                .iter()
                .any(|(_, module)| module.scene == preview.scene);

        if is_selected == should_be_selected {
            continue;
        }

        if should_be_selected {
            commands.entity(entity).insert(SelectedSelectPreview);
            continue;
        }

        commands.entity(entity).remove::<SelectedSelectPreview>();
    }
}

fn add_module_on_collapsed_wfc_tile_state(
    mut commands: Commands,
    q_previews: Query<&Preview>,
    q_tile_states: Query<
        (&Transform, &WFCTileState<WFCTileTransformAxis3D, EditorTileType>),
        (
            With<Cell<WFCOutputViewMarker>>,
            Changed<WFCTileState<WFCTileTransformAxis3D, EditorTileType>>,
        ),
    >,
) {
    for (transform, tile_state) in q_tile_states.iter() {
        match tile_state {
            WFCTileState::<WFCTileTransformAxis3D, EditorTileType>::Collapsed(tile) if tile.is_some() => {
                let WithWFCType(type_id, tile) = tile.as_ref().unwrap();

                let Some(preview) = q_previews
                    .iter()
                    .find(|preview| &preview.model.0 == type_id)
                else {
                    continue;
                };

                let modules = Modules(HashMap::from([(
                    type_id.clone(),
                    Module {
                        scene: preview.scene.clone(),
                        model: WFCTile::Concrete(tile.clone()),
                    },
                )]));

                commands.trigger(SpawnModulesCell::<WFCOutputViewMarker>::new(
                    modules,
                    transform.translation.as_ivec3(),
                    true,
                ));
            }
            _ => (),
        }
    }
}

fn set_cell_render_layer<M: WithRenderLayer + Send + Sync + 'static>(
    event: On<Add, Cell<M>>,
    mut commands: Commands,
) {
    commands
        .entity(event.entity)
        .insert(RenderLayers::layer(M::RENDER_LAYER));
}
