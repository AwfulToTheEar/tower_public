use bevy::prelude::*;
use bevy_inspector_egui::bevy_inspector::ui_for_world;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::Ui;

pub fn setup_inspector(In(mut ui): In<Ui>, world: &mut World) -> Ui {
    egui::ScrollArea::vertical().show(&mut ui, |ui| {
        ui_for_world(world, ui);
    });

    ui
}
