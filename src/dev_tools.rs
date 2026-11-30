//use audionimbus::bevy::SpatialAudioDebugPlugin;
use crate::screens::Screen;
use avian3d::prelude::{CollisionLayers, PhysicsDebugPlugin};
use bevy::dev_tools::states::log_transitions;
use bevy::prelude::*;
use bevy_inspector_egui::quick::FilterQueryInspectorPlugin;
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

pub fn plugin(app: &mut App) {
    app.add_plugins((
        EguiPlugin::default(),
        WorldInspectorPlugin::new(),
        FilterQueryInspectorPlugin::<With<CollisionLayers>>::default(),
        //SpatialAudioDebugPlugin::default(),
        PhysicsDebugPlugin,
    ))
    .add_systems(Update, log_transitions::<Screen>);
}
