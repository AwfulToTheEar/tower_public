use crate::general_controls::{SpawnAnythingCell, SpawnModulesCell};
use crate::preview::{Preview, SelectedSelectPreview};
use crate::select_mode::Selected;
use bevy::prelude::*;
use std::collections::HashMap;
use std::default::Default;
use wfc::prelude::{WFCInputTile, WFCTile, WFCTileTransformAxis3D, WithWFCType};

pub fn plugin(app: &mut App) {
    app.init_resource::<ModuleCycleInterval>().add_systems(
        Update,
        (
            update_modules_on_preview_selection,
            update_previews_on_module_selection,
            tick_module_cycle,
            cycle_modules,
            set_wfc_input_tile,
            set_module_scene,
        )
            .chain(),
    );
}

#[derive(Resource)]
pub struct ModuleCycleInterval(pub Option<Timer>);

impl Default for ModuleCycleInterval {
    fn default() -> Self {
        Self(Some(Timer::from_seconds(1., TimerMode::Repeating)))
    }
}

#[derive(Component, Clone, Default)]
pub struct Cell;

#[derive(Component, Clone, Default)]
pub struct Overwrite;

#[derive(Component, Eq, PartialEq, Debug, Clone)]
pub struct Modules(pub HashMap<String, Module>);

#[derive(Component, Default, Clone)]
pub struct ModuleIndex(pub usize);

#[derive(Component, Default, Clone)]
pub struct ModuleScene;

#[derive(Component, Default, Clone)]
pub struct CycleModule;

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Module {
    pub scene: Handle<WorldAsset>,
    pub tile: WFCTile<WFCTileTransformAxis3D>,
}

impl Module {
    pub fn new(scene: Handle<WorldAsset>, tile: WFCTile<WFCTileTransformAxis3D>) -> Self {
        Self { scene, tile }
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

fn set_wfc_input_tile(
    q_cells: Query<(Entity, &Modules), (With<Cell>, Changed<Modules>)>,
    mut commands: Commands,
) {
    for (entity, modules) in q_cells.iter() {
        commands.entity(entity).insert(WFCInputTile::Something(
            modules
                .0
                .iter()
                .map(|(id, module)| WithWFCType(id.clone(), module.tile.clone()))
                .collect::<Vec<_>>()
                .into(),
        ));
    }
}

fn set_module_scene(
    mut commands: Commands,
    q_cells: Query<
        (&ModuleIndex, &Modules, &Children),
        (With<Cell>, Or<(Changed<ModuleIndex>, Changed<Modules>)>),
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

fn update_modules_on_preview_selection(
    mut commands: Commands,
    removed: RemovedComponents<SelectedSelectPreview>,
    changed: Query<(), (With<Preview>, Changed<SelectedSelectPreview>)>,
    q_selected_previews: Query<&Preview, With<SelectedSelectPreview>>,
    mut q_selected_cells: Query<
        (Entity, Option<&mut Modules>, Has<Overwrite>, &Transform),
        (With<Cell>, With<Selected>),
    >,
) {
    if removed.is_empty() && changed.is_empty() {
        return;
    }

    info!("selected previews changed");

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
        info!(
            "selected previews empty: {}",
            q_selected_previews.is_empty()
        );

        if q_selected_previews.is_empty() {
            commands.entity(entity).despawn();
            commands.trigger(SpawnAnythingCell {
                cell: transform.translation.as_ivec3(),
                selected: true,
            });

            continue;
        }

        let new_modules = Modules(q_selected_previews
            .iter()
            .cloned()
            .map(|Preview { module, scene, .. }| (module.0, Module::new(scene, module.1)))
            .collect());

        let Some(modules) = modules.as_mut() else {
            commands.entity(entity).despawn();
            commands.trigger(SpawnModulesCell {
                cell: transform.translation.as_ivec3(),
                selected: true,
                modules: new_modules,
            });
            continue;
        };

        **modules = new_modules;

        if overwrite {
            commands.entity(entity).remove::<Overwrite>();
        }
    }
}

fn update_previews_on_module_selection(
    mut commands: Commands,
    q_selected_cells: Query<Option<&Modules>, (With<Cell>, Changed<Selected>)>,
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
        let should_be_selected = first_modules.is_some() &&
            first_modules.unwrap().0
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
