use bevy::asset::uuid::Uuid;
use bevy::camera::RenderTarget;
use bevy::input::mouse::MouseMotion;
use bevy::picking::pointer::{Location, PointerAction, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::{Ui, WidgetText};
use egui_tiles::{Tile, TileId, Tree, UiResponse};
use crate::world::MainCamera;

pub fn plugin(app: &mut App) {
    app.add_systems(PreUpdate, update_pane_data)
        .add_systems(Update, (write_pointer_inputs, log_mouse_movements));
}

#[derive(Resource)]
pub struct EguiTree(pub Tree<Pane>);

pub struct Pane {
    id: i32,
    cursor_last: Option<Vec2>,
    pointer_inputs: Vec<PointerInput>,
    render_target: Option<RenderTarget>,
    primary_window: Option<Entity>,
}

impl FromWorld for EguiTree {
    fn from_world(world: &mut World) -> Self {
        let mut next_view_nr = 0;
        let mut gen_pane = move || {
            let pane = Pane{
                id: next_view_nr,
                cursor_last: None,
                pointer_inputs: Vec::new(),
                render_target: None,
                primary_window: None,
            };
            next_view_nr += 1;
            pane
        };

        let mut tiles = egui_tiles::Tiles::default();

        let mut tabs = vec![];
        tabs.push({
            let children = (0..7).map(|_| tiles.insert_pane(gen_pane())).collect();
            tiles.insert_horizontal_tile(children)
        });
        tabs.push({
            let cells = (0..11).map(|_| tiles.insert_pane(gen_pane())).collect();
            tiles.insert_grid_tile(cells)
        });
        tabs.push(tiles.insert_pane(gen_pane()));

        let root = tiles.insert_tab_tile(tabs);

        let tree = egui_tiles::Tree::new("my_tree", root, tiles);

        Self(tree)
    }
}

pub struct TreeBehaviour;

const POINTER_ID: PointerId = PointerId::Custom(Uuid::from_u128(90870987));

impl egui_tiles::Behavior<Pane> for TreeBehaviour {
    fn tab_title_for_pane(&mut self, pane: &Pane) -> WidgetText {
        format!("Pane {}", pane.id).into()
    }

    fn pane_ui(&mut self, ui: &mut Ui, tile_id: TileId, pane: &mut Pane) -> UiResponse {
        egui::CentralPanel::default().show_inside::<Option<()>>(ui, |ui| {
            ui.add(egui::Label::new(format!("Content of Pane {}", pane.id,)));
            let res = ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::hover());

            if res.hovered() {
                let target = pane.render_target.as_ref()?;

                let target_normalized = target
                    .normalize(pane.primary_window)
                    .unwrap();

                let position = res.hover_pos().map(|pos| {
                    let pos = (pos - res.rect.min);

                    Vec2::new(pos.x as f32, pos.y as f32)
                })?;

                pane.pointer_inputs.push(PointerInput::new(
                    POINTER_ID,
                    Location {
                        target: target_normalized,
                        position,
                    },
                    PointerAction::Move {
                        delta: position - *pane.cursor_last.get_or_insert(position),
                    },
                ));

                pane.cursor_last = Some(position);
            }

            Some(())
        });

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

fn update_pane_data(mut tree: ResMut<EguiTree>, render_target: Query<&RenderTarget, With<MainCamera>>, primary_window: Query<Entity, With<PrimaryWindow>>) {
    for pane in tree.0.tiles.tiles_mut().flat_map(|tile| match tile {
        Tile::Pane(pane) => Some(pane),
        _ => None,
    }) {
        pane.render_target = render_target.single().ok().cloned();
        pane.primary_window = primary_window.single().ok();
    }
}

fn write_pointer_inputs(mut tree: ResMut<EguiTree>, mut pointer_inputs: MessageWriter<PointerInput>) {
    for pane in tree.0.tiles.tiles_mut().flat_map(|tile| match tile {
        Tile::Pane(pane) => Some(pane),
        _ => None,
    }) {
        pointer_inputs.write_batch(pane.pointer_inputs.drain(..));
    }
}

fn log_mouse_movements(mut movements: MessageReader<PointerInput>) {
    for delta in movements.read().flat_map(|movement| {
        if movement.pointer_id != POINTER_ID {
            return None;
        }

        match movement.action {
            PointerAction::Move { delta } => Some(delta),
            _ => None,
        }
    }) {
        info!("ui pointer moved by {:?}", delta);
    }
}