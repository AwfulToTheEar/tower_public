mod flycam;
mod general_controls;
mod multi_select;
mod single_select;
mod utils;
mod world;

use avian3d::PhysicsPlugins;
use bevy::prelude::*;
use bevy_enhanced_input::EnhancedInputPlugin;
use bevy_inspector_egui::bevy_egui::EguiPlugin;
use bevy_inspector_egui::quick::WorldInspectorPlugin;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            PhysicsPlugins::default(),
            EnhancedInputPlugin,
            EguiPlugin::default(),
            WorldInspectorPlugin::default(),
        ))
        .add_plugins((
            world::plugin,
            general_controls::plugin,
            flycam::plugin,
            single_select::plugin,
            multi_select::plugin,
        ))
        .run();
}
