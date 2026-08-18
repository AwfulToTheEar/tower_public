use crate::ui::tiles::{Pane, PaneBuilder, build_pane_ui};
use crate::ui::{EguiViewport, FilePath};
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

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct FileSettings;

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
    q_inputs: Query<(&Transform, &WFCInputTile<WFCTileTransformAxis3D>)>,
    mut file_path: ResMut<FilePath>,
) {
    ui.push_id::<Result>("right_panel", |ui| {
        ui.label("File");
        ui.separator();
        ui.text_edit_singleline(&mut file_path.0);
        let res = ui.button("Save");

        if res.clicked() {
            commands.queue(SaveSettingsSync::IfChanged);

            let mut file = File::create(
                Path::new("assets/")
                    .join(AssetPath::from(format!("{}.input.ron", file_path.0)).path()),
            )?;

            let input_tiles = q_inputs
                .iter()
                .map(|(transform, input)| (transform.translation.as_ivec3(), input.clone()))
                .collect::<HashMap<_, _>>();

            let res = file.write_all(to_string(&WFCInput::from(input_tiles))?.as_bytes());
        }

        ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::hover());

        Ok(())
    });
}
