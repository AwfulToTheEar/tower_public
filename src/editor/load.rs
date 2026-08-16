use crate::assets::{InputAsset, InputAssetState, ModuleSceneAssets, SelectedCollection};
use crate::cell::{Cell, Module, Modules};
use crate::general_controls::{SpawnAnythingCell, SpawnModulesCell};
use crate::preview::Preview;
use bevy::prelude::*;
use std::collections::HashMap;
use wfc::prelude::{WFCInput, WFCInputTile, WFCTileTransformAxis3D, WFCWorldBounds};

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(InputAssetState::Loaded), load_input);
}

fn load_input(
    mut commands: Commands,
    input_asset: Res<InputAsset>,
    input_assets: Res<Assets<WFCInput<UVec3, IVec3, WFCTileTransformAxis3D>>>,
    q_previews: Query<&Preview>,
    q_cells: Query<Entity, With<Cell>>,
) {
    let Some(input) = input_assets.get(input_asset.input.id()) else {
        return;
    };

    for entity in q_cells.iter() {
        commands.entity(entity).despawn();
    }

    for (index, input_tile) in input.tiles.iter().enumerate() {
        let position =
            input.bounds.get_position(index).as_ivec3() + input.offset.unwrap_or_default();

        match input_tile {
            WFCInputTile::Anything => commands.trigger(SpawnAnythingCell {
                cell: position,
                selected: false,
            }),
            WFCInputTile::Something(tileset) => {
                let mut modules = HashMap::default();
                for ((type_id, tile)) in tileset.iter() {
                    let Some(module) = q_previews.iter().find_map(|preview| {
                        (preview.module.0 == *type_id).then(|| Module {
                            scene: preview.scene.clone(),
                            tile: tile.clone(),
                        })
                    }) else {
                        continue;
                    };

                    modules.insert(type_id.clone(), module);
                }
                commands.trigger(SpawnModulesCell {
                    cell: position,
                    selected: false,
                    modules: Modules(modules),
                });
            }
            _ => (),
        };
    }
}
