use crate::general_controls::GeneralControls;
use crate::ui::EguiPointer;
use crate::ui::tiles::{Pane, PaneBuilder, PaneType, build_pane_ui, WithPointerId, update_pointer, PaneTypeTrait};
use crate::ui::top::setup_top;
use crate::world::{MainCamera, WithRenderLayer};
use bevy::asset::uuid::Uuid;
use bevy::camera::RenderTarget;
use bevy::camera::visibility::{Layer};
use bevy::ecs::entity_disabling::Disabled;
use bevy::ecs::system::RunSystemError;
use bevy::picking::pointer::{Location, PointerAction, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_inspector_egui::bevy_egui::EguiContexts;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::Ui;
use polymorphic_enum::PolymorphicEnumVariant;

pub fn plugin(app: &mut App) {
    app
        .init_resource::<EguiPointer<CameraViewMarker>>()
        .add_systems(Update, update_pointer::<CameraViewMarker>);
}

pub trait WithCursorLast {
    fn cursor_last(&self) -> &Option<Vec2>;
    fn cursor_last_mut(&mut self) -> &mut Option<Vec2>;
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CameraView {
    pub cursor_last: Option<Vec2>,
}

impl WithCursorLast for CameraView {
    fn cursor_last(&self) -> &Option<Vec2> {
        &self.cursor_last
    }

    fn cursor_last_mut(&mut self) -> &mut Option<Vec2> {
        &mut self.cursor_last
    }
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
                build_pane_ui(setup_camera_view::<CameraViewMarker, CameraView>, world, ui, pane)?;

                Ok(())
            },
        );
        Ok(())
    }
}

#[derive(Eq, PartialEq, Clone, Copy, Hash, Debug, Default)]
pub struct CameraViewMarker;

impl WithPointerId for CameraViewMarker {
    const POINTER_ID: PointerId = PointerId::Custom(Uuid::from_u128(111111111));
}

impl WithRenderLayer for CameraViewMarker {
    const RENDER_LAYER: Layer = 1;
}

pub fn setup_camera_view<M: WithPointerId + Send + Sync + 'static + Unpin + Default + Clone, T: WithCursorLast>(
    (InMut(ui), InMut(pane)): (InMut<Ui>, InMut<Pane>),
    mut commands: Commands,
    s_camera: Single<(&Camera, &RenderTarget, &MainCamera<M>)>,
    s_primary_window: Single<Entity, With<PrimaryWindow>>,
    s_general_controls: Single<Entity, (With<GeneralControls<M>>, Allow<Disabled>)>,
    mut pointer_inputs: MessageWriter<PointerInput>,
    contexts: EguiContexts,
) where PaneType: PolymorphicEnumVariant<T> {
    let camera_view: &mut T = &mut pane.pane_type.get_mut();

    let (camera, target, main_camera) = s_camera.into_inner();

    let texture_id = contexts.image_id(main_camera.target.id()).unwrap();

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
                M::POINTER_ID,
                Location {
                    target: target_normalized,
                    position,
                },
                PointerAction::Move {
                    delta: position - *camera_view.cursor_last_mut().get_or_insert(position),
                },
            ));

            *camera_view.cursor_last_mut() = Some(position);
        }

        Some(())
    });
}
