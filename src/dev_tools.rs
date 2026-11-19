use crate::game::sound_propagation::SoundPropagationVolume;
use crate::screens::Screen;
use avian3d::prelude::PhysicsDebugPlugin;
use bevy::dev_tools::states::log_transitions;
use bevy::prelude::*;
use bevy_inspector_egui::quick::FilterQueryInspectorPlugin;
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};
use bevy_sonus::SonusEmitter;
use bevy_sonus::ecs::SonusControlRef;

pub fn plugin(app: &mut App) {
    app.add_plugins((
        EguiPlugin::default(),
        WorldInspectorPlugin::new(),
        FilterQueryInspectorPlugin::<With<SoundPropagationVolume>>::default(),
        //PhysicsDebugPlugin,
    ))
    .add_systems(Update, log_transitions::<Screen>);
}
