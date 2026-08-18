use bevy::ecs::system::RunSystemError;
use bevy::prelude::*;
use bevy_inspector_egui::bevy_inspector::ui_for_world;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::Ui;
use crate::ui::tiles::{build_pane_ui, Pane, PaneBuilder};

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Inspector;

impl PaneBuilder for Inspector {
    fn setup_pane(&self, world: &mut World, ui: &mut Ui, pane: &mut Pane) -> Result<(), RunSystemError> {
        egui::CentralPanel::default().show_inside::<std::result::Result<(), RunSystemError>>(ui, |ui| {
            build_pane_ui(setup_inspector, world, ui, pane)?;

            Ok(())
        });
        Ok(())
    }
}

pub fn setup_inspector((InMut(ui), InMut(pane)): (InMut<Ui>, InMut<Pane>),
                        world: &mut World) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui_for_world(world, ui);
    });
}
