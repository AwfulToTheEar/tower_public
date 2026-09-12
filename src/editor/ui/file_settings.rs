use crate::assets::{InputAssetState, InputHandles, InputPath};
use crate::cell::Cell;
use crate::ui::tiles::{Pane, PaneBuilder, PaneType, build_pane_ui};
use crate::ui::{EguiViewport, InputFilePath};
use bevy::asset::AssetPath;
use bevy::ecs::system::RunSystemError;
use bevy::prelude::*;
use bevy::settings::SaveSettingsSync;
use bevy::window::PrimaryWindow;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::Ui;
use ron::to_string;
use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use wfc::prelude::{WFCInput, WFCInputTile, WFCTileTransformAxis3D};
use crate::EditorTileType;
use crate::ui::camera_view::{CameraView, CameraViewMarker};

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct FileSettings {
    pub file_path: String,
}

impl PaneBuilder for FileSettings {
    fn setup_pane(
        &self,
        world: &mut World,
        ui: &mut Ui,
        pane: &mut Pane,
    ) -> Result<(), RunSystemError> {
        egui::CentralPanel::default().show_inside::<std::result::Result<(), RunSystemError>>(
            ui,
            |ui| {
                build_pane_ui(setup_file_settings, world, ui, pane)?;
                Ok(())
            },
        );
        Ok(())
    }
}

pub fn setup_file_settings(
    (InMut(ui), InMut(pane)): (InMut<Ui>, InMut<Pane>),
    mut commands: Commands,
    inputs: Res<InputHandles>,
    mut file_path: ResMut<InputFilePath>,
    mut next_input_asset_state: ResMut<NextState<InputAssetState>>,
    q_inputs: Query<(&Transform, &WFCInputTile<WFCTileTransformAxis3D, EditorTileType>)>,
    q_cells: Query<Entity, With<Cell<CameraViewMarker>>>,
) {
    let PaneType::FileSettings(file_settings) = &mut pane.pane_type else {
        panic!("Pane type is not FileSettings");
    };

    file_settings.file_path = file_path.0.path_without_extension().to_string();

    ui.push_id::<Result>("right_panel", |ui| {
        ui.label("File");
        ui.separator();
        let res = ui.text_edit_singleline(&mut file_settings.file_path);

        if res.changed() {
            **file_path = InputPath::try_from(AssetPath::from(format!(
                "{}.input.ron",
                file_settings.file_path
            )))?
        }

        ui.horizontal::<Result>(|ui| {
            let res = ui.button("New");

            if res.clicked() {
                **file_path = InputPath::try_from(AssetPath::from("new"))?;

                for entity in q_cells.iter() {
                    commands.entity(entity).despawn();
                }
            }

            let res = ui.button("Save");

            if res.clicked() {
                commands.queue(SaveSettingsSync::IfChanged);

                let mut file = File::create(file_path.full_path())?;

                let input_tiles = q_inputs
                    .iter()
                    .map(|(transform, input)| (transform.translation.as_ivec3(), input.clone()))
                    .collect::<HashMap<_, _>>();

                let _ = file.write_all(to_string(&WFCInput::from(input_tiles))?.as_bytes());

                let current_path =
                    InputPath::try_from(AssetPath::from(file_settings.file_path.clone()))?;

                if current_path == **file_path {
                    return Ok(());
                }

                next_input_asset_state.set(InputAssetState::Loading);
            }

            Ok(())
        });

        ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::hover());

        Ok(())
    });
}
