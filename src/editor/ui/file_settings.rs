use crate::ui::{EguiViewport, FilePath};
use bevy::asset::AssetPath;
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

pub fn setup_file_settings(
    In(mut ui): In<Ui>,
    mut commands: Commands,
    q_inputs: Query<(&Transform, &WFCInputTile<WFCTileTransformAxis3D>)>,
    mut file_path: ResMut<FilePath>,
) -> Ui {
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

    ui
}
