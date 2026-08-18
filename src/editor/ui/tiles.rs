use crate::ui::camera_view::{setup_camera_view};
use crate::ui::inspector::{setup_inspector};
use crate::ui::module_settings::{setup_module_settings};
use crate::ui::file_settings::{setup_file_settings};
use crate::ui::top::setup_top;
use bevy::ecs::system::{RunSystemOnce, SystemId};
use bevy::prelude::*;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::{Id, Response, Sense, Ui, UiBuilder, WidgetText, ahash};
use egui_tiles::{
    Container, Linear, LinearDir, Shares, SimplificationOptions, TabState, Tile, TileId, Tiles,
    Tree, UiResponse,
};
use std::collections::HashMap;
use impl_trait_for_tuples::impl_for_tuples;
use polymorphic_enum::polymorphic_enum;

pub fn plugin(app: &mut App) {
    app.init_resource::<EguiPointer>()
        .init_resource::<EguiTree>();
}

#[derive(Resource, Default, Debug)]
pub struct EguiPointer {
    pub delta: Vec2,
    pub position: Vec2,
}

#[derive(Clone)]
pub struct Pane {
    id: i32,
    pane_type: PaneType,
}

trait BuildPaneUi<M> {
    fn build_ui(self, world: &mut World, ui: &mut Ui);
}

impl<M, T: IntoSystem<In<Ui>, Ui, M>> BuildPaneUi<M> for T {
    fn build_ui(self, world: &mut World, ui: &mut Ui) {
        let child_ui = ui.new_child(UiBuilder::new());
        let Ok(output) = world.run_system_once_with(self, child_ui) else {
            return;
        };
        ui.advance_cursor_after_rect(output.min_rect());
    }
}

polymorphic_enum!(
    pub trait PaneBuilder {
        fn setup_pane(&self, world: &mut World, ui: &mut Ui);
    }

    #[derive(Clone)]
    pub enum PaneType {
        CameraView,
        ModuleSettings,
        Inspector,
        FileSettings,
    }
);

impl PaneBuilder for CameraView {
    fn setup_pane(&self, world: &mut World, ui: &mut Ui) {
        setup_top.build_ui(world, ui);
        setup_camera_view.build_ui(world, ui);
    }
}

impl PaneBuilder for ModuleSettings {
    fn setup_pane(&self, world: &mut World, ui: &mut Ui) {
        setup_module_settings.build_ui(world, ui);
    }
}

impl PaneBuilder for Inspector {
    fn setup_pane(&self, world: &mut World, ui: &mut Ui) {
        setup_inspector.build_ui(world, ui);
    }
}

impl PaneBuilder for FileSettings {
    fn setup_pane(&self, world: &mut World, ui: &mut Ui) {
        setup_file_settings.build_ui(world, ui);
    }
}

#[derive(Resource)]
pub struct EguiTree(pub Tree<Pane>);

impl FromWorld for EguiTree {
    fn from_world(world: &mut World) -> Self {
        let mut next_id = 0;
        let mut get_id = || {
            let id = next_id;
            next_id += 1;
            id
        };

        let camera_view_pane = Pane {
            id: get_id(),
            pane_type: CameraView.into(),
        };

        let module_settings_pane = Pane {
            id: get_id(),
            pane_type: ModuleSettings.into(),
        };

        let inspector_pane = Pane {
            id: get_id(),
            pane_type: Inspector.into(),
        };

        let file_settings_pane = Pane {
            id: get_id(),
            pane_type: FileSettings.into(),
        };

        let mut tiles = egui_tiles::Tiles::default();

        let module_settings = tiles.insert_pane(module_settings_pane);

        let inspector = tiles.insert_pane(inspector_pane);

        let sidebar_left = tiles.insert_tab_tile(vec![module_settings, inspector]);

        let main = tiles.insert_pane(camera_view_pane);

        let sidebar_right = tiles.insert_pane(file_settings_pane);

        let mut root_container = Linear::new(
            LinearDir::Horizontal,
            vec![sidebar_left, main, sidebar_right],
        );

        root_container.shares.set_share(main, 3.);

        let root = tiles.insert_container(Container::Linear(root_container));

        let tree = egui_tiles::Tree::new("my_tree", root, tiles);

        Self(tree)
    }
}

pub struct TreeBehaviour<'a>(pub &'a mut World);

impl<'a> egui_tiles::Behavior<Pane> for TreeBehaviour<'a> {
    fn tab_title_for_pane(&mut self, pane: &Pane) -> WidgetText {
        format!("Pane {}", pane.id).into()
    }

    fn pane_ui(&mut self, ui: &mut Ui, tile_id: TileId, pane: &mut Pane) -> UiResponse {
        pane.pane_type.setup_pane(self.0, ui);

        egui_tiles::UiResponse::None
    }

    fn simplification_options(&self) -> SimplificationOptions {
        SimplificationOptions {
            all_panes_must_have_tabs: true,
            ..default()
        }
    }
}
