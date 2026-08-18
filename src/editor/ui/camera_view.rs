use crate::ui::EguiPointer;
use crate::world::MainCamera;
use bevy::asset::uuid::Uuid;
use bevy::camera::RenderTarget;
use bevy::picking::pointer::{Location, PointerAction, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_inspector_egui::bevy_egui::EguiContexts;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::Ui;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, update_pointer);
}

const POINTER_ID: PointerId = PointerId::Custom(Uuid::from_u128(90870987));

pub fn setup_camera_view(
    In(mut ui): In<Ui>,
    s_camera: Single<(&Camera, &RenderTarget, &MainCamera)>,
    s_primary_window: Single<Entity, With<PrimaryWindow>>,
    mut pointer_inputs: MessageWriter<PointerInput>,
    contexts: EguiContexts,
    mut cursor_last: Local<Option<Vec2>>,
) -> Ui {
    let (camera, target, main_camera) = s_camera.into_inner();

    let texture_id = contexts.image_id(main_camera.0.id()).unwrap();

    let target_size = camera.physical_target_size().unwrap();

    ui.push_id("camera_view", |ui| {
        let texture = egui::load::SizedTexture::new(
            texture_id,
            egui::Vec2::new(target_size.x as f32, target_size.y as f32),
        );

        let res = ui.add(
            egui::Image::new(texture)
                .sense(egui::Sense::drag())
                .maintain_aspect_ratio(true)
                .max_width(ui.available_width()),
        );

        if res.hovered() || res.dragged() {
            let target_normalized = target.normalize(Some(*s_primary_window)).unwrap();

            let size = camera.logical_target_size().unwrap();

            let position = res.hover_pos().map(|pos| {
                let pos = (pos - res.rect.min) / res.rect.size();

                Vec2::new(pos.x as f32, pos.y as f32) * size
            })?;

            pointer_inputs.write(PointerInput::new(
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

    ui
}

fn update_pointer(mut egui_pointer: ResMut<EguiPointer>, mut inputs: MessageReader<PointerInput>) {
    egui_pointer.delta = Vec2::ZERO;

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

    info!("Pointer moved {:?}", egui_pointer);
}
