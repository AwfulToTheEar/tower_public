pub mod camera_view;
mod file_settings;
mod inspector;
mod module_settings;
mod tiles;
mod top;
mod input_selection;
pub mod wfc_output_view;

use crate::cell::{Cell, Modules, Overwrite};
use crate::general_controls::{ControlMode, GeneralControls, SelectType};
use crate::preview::{Preview, SelectedBuildPreview, SelectedSelectPreview};
use crate::ui::tiles::{EguiTree, Pane, TreeBehaviour};
use crate::world::{GroundPlain, MainCamera};
use bevy::asset::AssetPath;
use bevy::asset::uuid::Uuid;
use bevy::camera::{RenderTarget, Viewport};
use bevy::ecs::entity_disabling::Disabled;
use bevy::ecs::system::{RunSystemOnce, SystemParam, SystemState};
use bevy::picking::pointer::{Location, PointerAction, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::settings::SettingsGroup;
use bevy::settings::{ReflectSettingsGroup, SaveSettingsSync};
use bevy::window::PrimaryWindow;
use bevy_inspector_egui::bevy_egui::{EguiContexts, EguiPrimaryContextPass};
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::{LayerId, Ui, UiBuilder, WidgetText};
use egui_tiles::{TileId, Tree, UiResponse};
use enum_iterator::all;
use ron::to_string;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Write;
use std::path::Path;
use wfc::prelude::{
    WFCInput, WFCInputTile, WFCPossibleTile, WFCTile, WFCTileRotation, WFCTileTransformAxis3D,
    WithWFCType,
};

pub use tiles::EguiPointer;
use crate::assets::InputPath;
use crate::ui::camera_view::{CameraView, CameraViewMarker};
use crate::ui::wfc_output_view::WFCOutputViewMarker;

pub(crate) fn plugin(app: &mut App) {
    app.add_plugins((tiles::plugin, camera_view::plugin, wfc_output_view::plugin))
        .init_resource::<EguiViewport>()
        .add_systems(EguiPrimaryContextPass, (disable_general_controls::<CameraViewMarker>, disable_general_controls::<WFCOutputViewMarker>, setup_ui, setup_tiles).chain());
}

#[derive(Resource, Default)]
struct EguiViewport(Option<Ui>);

#[derive(Resource, SettingsGroup, Reflect, Default, Deref, DerefMut)]
#[reflect(Resource, SettingsGroup, Default)]
pub struct InputFilePath(InputPath);

fn setup_ui(mut contexts: EguiContexts, mut egui_viewport: ResMut<EguiViewport>) -> Result {
    let ctx = contexts.ctx_mut()?;

    egui_viewport.0 = Some(Ui::new(
        ctx.clone(),
        "viewport".into(),
        UiBuilder::new()
            .layer_id(LayerId::background())
            .max_rect(ctx.viewport_rect()),
    ));

    Ok(())
}

fn setup_tiles(world: &mut World) {
    let mut tree_inner = world.get_resource_mut::<EguiTree>().unwrap().0.clone();
    let mut viewport = world.get_resource_mut::<EguiViewport>().unwrap();

    let Some(viewport_ui) = viewport.0.as_mut() else {
        return;
    };

    let mut child_ui = viewport_ui.new_child(UiBuilder::new());

    egui::CentralPanel::default()
        .frame(egui::Frame::central_panel(child_ui.style()).inner_margin(0.))
        .show_inside(&mut child_ui, |ui| {
            let mut tree_behaviour = TreeBehaviour(world);

            tree_inner.ui(&mut tree_behaviour, ui);

            let mut tree = world.get_resource_mut::<EguiTree>().unwrap();

            tree.as_mut().0 = tree_inner;

            ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::hover());

            Some(())
        });

    let mut viewport = world.get_resource_mut::<EguiViewport>().unwrap();

    let Some(viewport_ui) = viewport.0.as_mut() else {
        return;
    };

    viewport_ui.advance_cursor_after_rect(child_ui.min_rect());
}

fn disable_general_controls<M: Send + Sync + 'static + Default + Unpin + Clone>(
    mut commands: Commands,
    s_general_controls: Single<Entity, With<GeneralControls<M>>>,
) {
    commands.entity(*s_general_controls).insert(Disabled);
}
