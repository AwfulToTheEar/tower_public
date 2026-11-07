use crate::assets::{InputAssetState, InputHandles, ModuleSceneHandles, SelectedCollection};
use crate::cell::{Cell, Module, Modules};
use crate::general_controls::{SpawnAnythingCell, SpawnModulesCell};
use crate::preview::Preview;
use crate::ui::InputFilePath;
use crate::ui::camera_view::{CameraView, CameraViewMarker};
use bevy::prelude::*;
use std::collections::HashMap;
use wfc::prelude::{WFCInput, WFCInputTile, WFCTileTransformAxis3D, WFCWorldBounds};
use crate::EditorTileType;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(InputAssetState::Loaded), load_input);
}

fn load_input(
    mut commands: Commands,
    input_file_path: Res<InputFilePath>,
    input_asset: Res<InputHandles>,
    input_assets: Res<Assets<WFCInput<UVec3, IVec3, WFCTileTransformAxis3D, EditorTileType>>>,
    q_previews: Query<&Preview>,
    q_cells: Query<Entity, With<Cell<CameraViewMarker>>>,
) -> Result {
    let input = input_assets
        .get(
            input_asset
                .get(&**input_file_path)
                .ok_or(BevyError::new(
                    Severity::Warning,
                    format!(
                        "no handle found for current input file path: {:?}",
                        **input_file_path
                    ),
                ))?
                .id(),
        )
        .ok_or_else(|| unreachable!())?;

    for entity in q_cells.iter() {
        commands.entity(entity).despawn();
    }

    for (index, input_tile) in input.tiles.iter().enumerate() {
        let position =
            input.bounds.get_position(index).as_ivec3() + input.offset.unwrap_or_default();

        match input_tile {
            WFCInputTile::Anything => {
                commands.trigger(SpawnAnythingCell::<CameraViewMarker>::new(position, false))
            }
            WFCInputTile::Something(tileset) => {
                let mut modules = HashMap::default();
                for ((type_id, tile)) in tileset.iter() {
                    let Some(module) = q_previews.iter().find_map(|preview| {
                        (preview.model.0 == *type_id).then(|| Module {
                            scene: preview.scene.clone(),
                            model: tile.clone(),
                        })
                    }) else {
                        continue;
                    };

                    modules.insert(type_id.clone(), module);
                }
                commands.trigger(SpawnModulesCell::<CameraViewMarker>::new(
                    Modules(modules),
                    position,
                    false,
                ));
            }
            _ => (),
        };
    }

    Ok(())
}
