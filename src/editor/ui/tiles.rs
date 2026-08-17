use crate::ui::camera_view::{update_camera_view, CameraViewInner};
use bevy::asset::uuid::Uuid;
use bevy::camera::RenderTarget;
use bevy::ecs::system::{SystemId, SystemState};
use bevy::picking::pointer::{Location, PointerAction, PointerId, PointerInput};
use bevy::prelude::*;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::{IntoAtoms, Ui, WidgetText};
use egui_tiles::{Tile, TileId, Tree, UiResponse};
use polymorphic_enum::polymorphic_enum;
use crate::ui::camera_view;

pub fn plugin(app: &mut App) {
    app.init_resource::<EguiPointer>()
        .init_resource::<EguiTree>()
        .add_systems(PreUpdate, update_pane_data);
}

#[derive(Resource, Default)]
pub struct EguiPointer {
    pub delta: Vec2,
    pub position: Vec2,
}

#[derive(Resource)]
pub struct EguiTree(pub Tree<Pane>);

pub struct Pane {
    id: i32,
    pub builder: Option<Box<dyn Fn(&mut Ui, &mut PaneType) + Send + Sync>>,
    system: SystemId<(), Box<dyn Fn(&mut Ui, &mut PaneType) + Send + Sync>>,
    pub(crate) pane_type: PaneType,
}

#[derive(Clone, Copy)]
pub struct PaneHandlers {
    pub(crate) build: SystemId<(), Box<dyn Fn(&mut Ui, &mut PaneType) + Send + Sync>>,
    pub(crate) output: SystemId<In<PaneType>, PaneType>
}

polymorphic_enum!(
    trait ManagePaneHandlers {
        fn set_handlers(&mut self, world: &mut World);
        fn get_handlers(&self) -> Option<PaneHandlers>;
    }
    
    pub enum PaneType {
        CameraView {
            handlers: PaneHandlers,
            inner: CameraViewInner
        },
        NoData,
    }
);

impl ManagePaneHandlers for CameraView {
    fn set_handlers(&mut self, world: &mut World) {
        self.handlers = self.inner.handlers(world);
    }
    fn get_handlers(&self) -> Option<PaneHandlers> {
        Some(self.handlers)
    }
}

impl ManagePaneHandlers for NoData {
    fn get_handlers(&self) -> Option<PaneHandlers> {
        None
    }   
}

impl FromWorld for EguiTree {
    fn from_world(world: &mut World) -> Self {
        let camera_view_pane = Pane {
            id: 0,
            builder: None,
            system: world.register_system(update_camera_view),
            pane_type: PaneType::CameraView {
                pointer_inputs: vec![],
                cursor_last: None,
            },
        };

        let mut tiles = egui_tiles::Tiles::default();

        let mut tabs = vec![];
        tabs.push(tiles.insert_pane(camera_view_pane));

        let root = tiles.insert_tab_tile(tabs);

        let tree = egui_tiles::Tree::new("my_tree", root, tiles);

        Self(tree)
    }
}

pub struct TreeBehaviour;

impl egui_tiles::Behavior<Pane> for TreeBehaviour {
    fn tab_title_for_pane(&mut self, pane: &Pane) -> WidgetText {
        format!("Pane {}", pane.id).into()
    }

    fn pane_ui(&mut self, ui: &mut Ui, tile_id: TileId, pane: &mut Pane) -> UiResponse {
        ui.add(egui::Label::new(format!("Content of Pane {}", pane.id,)));

        let Some(builder) = pane.builder.as_mut() else {
            return egui_tiles::UiResponse::None;
        };

        (builder)(ui, &mut pane.pane_type);

        if ui
            .add(egui::Button::new("Drag me!").sense(egui::Sense::drag()))
            .drag_started()
        {
            egui_tiles::UiResponse::DragStarted
        } else {
            egui_tiles::UiResponse::None
        }
    }
}

fn update_pane_data(world: &mut World) -> Result {
    let systems = world
        .get_resource_mut::<EguiTree>()
        .unwrap()
        .0
        .tiles
        .tiles()
        .flat_map(|tile| match tile {
            Tile::Pane(pane) => Some(pane.system.clone()),
            _ => None,
        })
        .collect::<Vec<_>>();

    let builders = systems
        .iter()
        .flat_map(|system| world.run_system(system.clone()).ok())
        .collect::<Vec<_>>();

    for (builder, pane) in builders.into_iter().zip(
        world
            .get_resource_mut::<EguiTree>()
            .unwrap()
            .0
            .tiles
            .tiles_mut()
            .flat_map(|tile| match tile {
                Tile::Pane(pane) => Some(pane),
                _ => None,
            }),
    ) {
        pane.builder = Some(builder);
    }

    Ok(())
}
