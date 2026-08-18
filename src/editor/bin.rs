mod assets;
mod build_mode;
mod cell;
mod flycam;
mod general_controls;
mod load;
mod multi_select;
mod multi_select_2d;
mod multi_select_3d;
mod preview;
mod select_mode;
mod single_select;
mod utils;
mod world;
mod ui;

use avian3d::PhysicsPlugins;
use avian3d::prelude::PhysicsDebugPlugin;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::settings::{SaveSettingsSync, SettingsPlugin};
use bevy::window::WindowCloseRequested;
use bevy::world_serialization::WorldInstanceReady;
use bevy_enhanced_input::EnhancedInputPlugin;
use bevy_inspector_egui::bevy_egui::EguiPlugin;
use bevy_inspector_egui::quick::WorldInspectorPlugin;
use bevy_skein::SkeinPlugin;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            SettingsPlugin::new("wfc.editor"),
            PhysicsPlugins::default(),
            EnhancedInputPlugin,
            PhysicsDebugPlugin,
            EguiPlugin::default(),
            SkeinPlugin::default(),
        ))
        .add_plugins((
            world::plugin,
            general_controls::plugin,
            flycam::plugin,
            single_select::plugin,
            multi_select::plugin,
            multi_select_2d::plugin,
            multi_select_3d::plugin,
            build_mode::plugin,
            select_mode::plugin,
            ui::plugin,
            assets::plugin,
            preview::plugin,
            cell::plugin,
            load::plugin,
        ))
        .add_observer(apply_render_layers_to_children)
        .add_systems(Update, on_window_close)
        .run();
}

fn on_window_close(mut close: MessageReader<WindowCloseRequested>, mut commands: Commands) {
    // Save settings immediately, then quit.
    if let Some(_close_event) = close.read().next() {
        info!("Saving settings...");
        commands.queue(SaveSettingsSync::IfChanged);
        commands.write_message(AppExit::Success);
    }
}

pub fn apply_render_layers_to_children(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    transforms: Query<&Transform, Without<RenderLayers>>,
    query: Query<(Entity, &RenderLayers)>,
) {
    let Ok((parent, render_layers)) = query.get(event.entity) else {
        return;
    };
    children.iter_descendants(parent).for_each(|entity| {
        if transforms.contains(entity) {
            commands.entity(entity).insert(render_layers.clone());
        }
    });
}
