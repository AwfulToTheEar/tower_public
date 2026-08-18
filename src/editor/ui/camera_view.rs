use crate::general_controls::GeneralControls;
use crate::ui::EguiPointer;
use crate::ui::tiles::{Pane, PaneBuilder, PaneType, build_pane_ui};
use crate::ui::top::setup_top;
use crate::world::MainCamera;
use bevy::asset::uuid::Uuid;
use bevy::camera::RenderTarget;
use bevy::ecs::entity_disabling::Disabled;
use bevy::ecs::system::RunSystemError;
use bevy::picking::pointer::{Location, PointerAction, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_inspector_egui::bevy_egui::EguiContexts;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::Ui;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, update_pointer);
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct CameraView {
    pub cursor_last: Option<Vec2>,
}

impl PaneBuilder for CameraView {
    fn setup_pane(
        &self,
        world: &mut World,
        ui: &mut Ui,
        pane: &mut Pane,
    ) -> Result<(), RunSystemError> {
        egui::CentralPanel::default().show_inside::<std::result::Result<(), RunSystemError>>(
            ui,
            |ui| {
                build_pane_ui(setup_top, world, ui, pane)?;
                build_pane_ui(setup_camera_view, world, ui, pane)?;

                Ok(())
            },
        );
        Ok(())
    }
}

const POINTER_ID: PointerId = PointerId::Custom(Uuid::from_u128(90870987));

pub fn setup_camera_view(
    (InMut(ui), InMut(pane)): (InMut<Ui>, InMut<Pane>),
    mut commands: Commands,
    s_camera: Single<(&Camera, &RenderTarget, &MainCamera)>,
    s_primary_window: Single<Entity, With<PrimaryWindow>>,
    s_general_controls: Single<Entity, (With<GeneralControls>, Allow<Disabled>)>,
    mut pointer_inputs: MessageWriter<PointerInput>,
    contexts: EguiContexts,
) {
    let PaneType::CameraView(camera_view) = &mut pane.pane_type else {
        panic!("Pane type is not CameraView");
    };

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
            commands.entity(*s_general_controls).remove::<Disabled>();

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
                    delta: position - *camera_view.cursor_last.get_or_insert(position),
                },
            ));

            camera_view.cursor_last = Some(position);
        }

        Some(())
    });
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
}
