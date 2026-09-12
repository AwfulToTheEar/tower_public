mod assets;
mod cell;
mod general_controls;
mod load;
mod preview;
mod ui;
mod utils;
mod world;

use crate::ui::camera_view::CameraViewMarker;
use crate::world::MainCamera;
use avian3d::PhysicsPlugins;
use avian3d::prelude::PhysicsDebugPlugin;
use bevy::camera::visibility::RenderLayers;
use bevy::ecs::entity_disabling::Disabled;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::settings::{SaveSettingsSync, SettingsPlugin};
use bevy::window::WindowCloseRequested;
use bevy::world_serialization::WorldInstanceReady;
use bevy_enhanced_input::EnhancedInputPlugin;
use bevy_inspector_egui::bevy_egui::EguiPlugin;
use bevy_inspector_egui::quick::FilterQueryInspectorPlugin;
use bevy_skein::SkeinPlugin;
use wfc::prelude::*;
use crate::general_controls::GeneralControls;
use crate::ui::wfc_output_view::WFCOutputViewMarker;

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
            wfc::prelude::plugin::<UVec3, WFCConstraintNeighbor3DCross, IVec3, WFCTileTransformAxis3D, EditorTileType>,
            world::plugin,
            general_controls::plugin_general,
            general_controls::plugin::<CameraViewMarker>,
            general_controls::plugin::<WFCOutputViewMarker>,
            ui::plugin,
            assets::plugin,
            preview::plugin,
            cell::plugin_general,
            cell::plugin::<CameraViewMarker>,
            cell::plugin::<WFCOutputViewMarker>,
            load::plugin,
        ))
        .add_observer(apply_render_layers_to_children_on_world_instance_ready)
        .add_systems(Update, (on_window_close, apply_render_layers_to_children))
        .run();
}

#[derive(Clone, Eq, Hash, PartialEq, Debug, Reflect, serde::Serialize, Default, WFCTileType)]
pub enum EditorTileType {
    #[default]
    RoomR,
    RoomRL,
    RoomRLB,
    RoomRLBF,
    Unknown(String),
}

fn on_window_close(mut close: MessageReader<WindowCloseRequested>, mut commands: Commands) {
    // Save settings immediately, then quit.
    if let Some(_close_event) = close.read().next() {
        commands.queue(SaveSettingsSync::IfChanged);
        commands.write_message(AppExit::Success);
    }
}

fn apply_render_layers_to_children_on_world_instance_ready(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    transforms: Query<&Transform, (Without<RenderLayers>, With<ChildOf>)>,
    query: Query<(Entity, &RenderLayers), With<Children>>,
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

pub fn apply_render_layers_to_children(
    mut commands: Commands,
    children: Query<&Children, Allow<Disabled>>,
    transforms: Query<&Transform, (Without<RenderLayers>, With<ChildOf>, Allow<Disabled>)>,
    query: Query<(Entity, &RenderLayers), (With<Children>, Allow<Disabled>)>,
) {
    for (parent, render_layers) in query.iter() {
        children.iter_descendants(parent).for_each(|entity| {
            if transforms.contains(entity) {
                commands.entity(entity).insert(render_layers.clone());
            }
        });
    }
}
