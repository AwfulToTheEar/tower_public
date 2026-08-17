use bevy::asset::uuid::Uuid;
use bevy::camera::RenderTarget;
use bevy::picking::pointer::{Location, PointerAction, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_inspector_egui::bevy_egui::EguiContexts;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::Ui;
use egui_tiles::Tile;
use crate::ui::EguiPointer;
use crate::ui::tiles::{EguiTree, Pane, PaneHandlers, PaneType};
use crate::world::MainCamera;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (write_pointer_inputs, update_pointer).chain());
}

#[derive(Event)]
pub struct UpdateCameraView<'b>(&'b mut dyn Fn(&mut Ui, &mut PaneType));

const POINTER_ID: PointerId = PointerId::Custom(Uuid::from_u128(90870987));

pub struct CameraViewInner {
    pointer_inputs: Vec<PointerInput>,
    cursor_last: Option<Vec2>,
}

impl CameraViewInner {
    pub fn handlers(world: &mut World) -> PaneHandlers {
        PaneHandlers {
            build: world.register_system(update_camera_view),
            output: world.register_system(write_pointer_inputs)
        }
    }
}

pub fn update_camera_view(
    s_camera: Single<(&Camera, &RenderTarget, &MainCamera)>,
    s_primary_window: Single<Entity, With<PrimaryWindow>>,
    contexts: EguiContexts,
) -> Box<dyn Fn(&mut Ui, &mut PaneType) + Send + Sync> {
    let (camera, target,) = (s_camera.0.clone(), s_camera.1.clone());

    let texture_id = contexts.image_id(s_camera.2.0.id()).unwrap();

    let primary_window = *s_primary_window;

    Box::new(move |ui, pane_type| {
        let PaneType::CameraView {pointer_inputs, cursor_last} = pane_type else {
            return;
        };

        egui::CentralPanel::default().show_inside::<Option<()>>(ui, |ui| {
            let texture = egui::load::SizedTexture::new(
                texture_id,
                ui.available_size_before_wrap(),
            );

            let res = ui.add(egui::Image::new(texture).sense(egui::Sense::drag()));

            if res.hovered() || res.dragged() {
                let target_normalized = target.normalize(Some(primary_window)).unwrap();

                let size = camera.logical_target_size().unwrap();

                let position = res.hover_pos().map(|pos| {
                    let pos = (pos - res.rect.min) / res.rect.size();

                    Vec2::new(pos.x as f32, pos.y as f32) * size
                })?;

                pointer_inputs.push(PointerInput::new(
                    POINTER_ID,
                    Location {
                        target: target_normalized,
                        position,
                    },
                    PointerAction::Move {
                        delta: position - *cursor_last.get_or_insert(position),
                    },
                ));

                *cursor_last = Some(position);
            }

            Some(())
        });
    })
}

fn write_pointer_inputs(
    In(pane_type): In<PaneType>,
    mut tree: ResMut<EguiTree>,
    mut pointer_inputs_writer: MessageWriter<PointerInput>,
) {
    pane_type;

pointer_inputs_writer.write_batch(pointer_inputs.drain(..));

    pane_type
}

fn update_pointer(mut egui_pointer: ResMut<EguiPointer>, mut inputs: MessageReader<PointerInput>) {
    let Some((delta, position)) = inputs
        .read()
        .flat_map(|movement| {
            if movement.pointer_id != POINTER_ID {
                return None;
            }

            let PointerAction::Move { delta } = movement.action else {
                return None;
            };

            Some((delta, movement.location.position))
        })
        .reduce(|acc, (delta, position)| (acc.0 + delta, position))
    else {
        return;
    };

    *egui_pointer = EguiPointer { delta, position };
}