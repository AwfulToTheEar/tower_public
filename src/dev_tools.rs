use avian3d::prelude::PhysicsDebugPlugin;
use crate::screens::Screen;
use bevy::dev_tools::states::log_transitions;
use bevy::prelude::*;
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

pub fn plugin(app: &mut App) {
    app.add_plugins((
        EguiPlugin::default(),
        WorldInspectorPlugin::new(),
        //PhysicsDebugPlugin,
    ))
    .add_systems(Update, log_transitions::<Screen>);
}
