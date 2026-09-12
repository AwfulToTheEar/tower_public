use crate::assets::{InputAssetState, InputHandles};
use crate::ui::InputFilePath;
use crate::ui::tiles::{EguiTree, Pane, PaneBuilder, PaneType, build_pane_ui};
use bevy::ecs::system::RunSystemError;
use bevy::prelude::*;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::Ui;
use egui_tiles::{Tile, TileId};

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct InputSelection;

impl PaneBuilder for InputSelection {
    fn setup_pane(
        &self,
        world: &mut World,
        ui: &mut Ui,
        pane: &mut Pane,
    ) -> Result<(), RunSystemError> {
        egui::CentralPanel::default().show_inside::<std::result::Result<(), RunSystemError>>(
            ui,
            |ui| {
                build_pane_ui(setup_input_selection, world, ui, pane)?;

                Ok(())
            },
        );
        Ok(())
    }
}

pub fn setup_input_selection(
    (InMut(ui), InMut(pane)): (InMut<Ui>, InMut<Pane>),
    inputs: Res<InputHandles>,
    mut file_path: ResMut<InputFilePath>,
    mut next_input_asset_state: ResMut<NextState<InputAssetState>>,
) {
    let res = egui::ScrollArea::vertical().show::<Result>(ui, |ui| {
        for path in inputs.input_collection.iter().map(|(path, _)| path.clone()) {
            let res = ui.selectable_label(**file_path == path, path.file_name());

            if res.clicked() {
                **file_path = path.clone();

                next_input_asset_state.set(InputAssetState::Loading);
            }
        }

        Ok(())
    });

    match res.inner {
        Ok(()) => (),
        Err(err) => panic!("error in input selection: {}", err),
    };
}
