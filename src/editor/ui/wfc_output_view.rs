use crate::assets::{ModuleMetadata, ModuleMetadataCollections, SelectedCollection};
use crate::cell::Cell;
use crate::ui::EguiPointer;
use crate::ui::camera_view::{CameraView, CameraViewMarker, WithCursorLast, setup_camera_view};
use crate::ui::tiles::{Pane, PaneBuilder, WithPointerId, build_pane_ui, update_pointer};
use crate::ui::top::setup_top;
use crate::world::WithRenderLayer;
use avian3d::parry::glamx::Vec2;
use bevy::asset::uuid::Uuid;
use bevy::camera::visibility::Layer;
use bevy::ecs::system::RunSystemError;
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::Ui;
use std::collections::HashMap;
use wfc::prelude::{
    Bounds, Collapse, Data, WFCConstraintNeighbor3DCross, WFCConstraints, WFCInput, WFCInputTile,
    WFCTile, WFCTileSet, WFCTileTransformAxis3D, WFCWorld,
};
use crate::EditorTileType;

pub fn plugin(app: &mut App) {
    app.init_resource::<EguiPointer<WFCOutputViewMarker>>()
        .add_systems(Update, update_pointer::<WFCOutputViewMarker>);
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WFCOutputView {
    pub cursor_last: Option<Vec2>,
}

impl WithCursorLast for WFCOutputView {
    fn cursor_last(&self) -> &Option<Vec2> {
        &self.cursor_last
    }

    fn cursor_last_mut(&mut self) -> &mut Option<Vec2> {
        &mut self.cursor_last
    }
}

impl PaneBuilder for WFCOutputView {
    fn setup_pane(
        &self,
        world: &mut World,
        ui: &mut Ui,
        pane: &mut Pane,
    ) -> bevy::prelude::Result<(), RunSystemError> {
        egui::CentralPanel::default().show_inside::<std::result::Result<(), RunSystemError>>(
            ui,
            |ui| {
                build_pane_ui(setup_top, world, ui, pane)?;
                build_pane_ui(setup_wfc_options, world, ui, pane)?;
                build_pane_ui(
                    setup_camera_view::<WFCOutputViewMarker, WFCOutputView>,
                    world,
                    ui,
                    pane,
                )?;

                Ok(())
            },
        );
        Ok(())
    }
}

#[derive(Eq, PartialEq, Clone, Copy, Hash, Debug, Default)]
pub struct WFCOutputViewMarker;

impl WithPointerId for WFCOutputViewMarker {
    const POINTER_ID: PointerId = PointerId::Custom(Uuid::from_u128(222222222));
}

impl WithRenderLayer for WFCOutputViewMarker {
    const RENDER_LAYER: Layer = 2;
}

fn setup_wfc_options(
    (InMut(ui), InMut(pane)): (InMut<Ui>, InMut<Pane>),
    mut commands: Commands,
    selected_collection: Res<SelectedCollection>,
    module_metadata: Res<ModuleMetadata>,
    module_metadata_collections: Res<Assets<ModuleMetadataCollections>>,
    q_wfc_inputs: Query<
        (&Transform, &WFCInputTile<WFCTileTransformAxis3D, EditorTileType>),
        With<Cell<CameraViewMarker>>,
    >,
) {
    ui.horizontal(|ui| {

        let res = ui.button("Generate");

        if res.clicked() {
            let input = WFCInput::from(
                q_wfc_inputs
                    .iter()
                    .map(|(transform, tile)| (transform.translation.as_ivec3(), tile.clone()))
                    .collect::<HashMap<_, _>>(),
            );

            let module_medatadata_collections =
                module_metadata_collections.get(module_metadata.collections.id())?;

            let collection = module_medatadata_collections
                .get(&selected_collection.0.clone()?)?
                .iter()
                .map(|(type_id, (_, tile))| (type_id.clone(), tile.clone()))
                .collect::<HashMap<_, _>>();

            let tile_set = WFCTileSet::<WFCTileTransformAxis3D, EditorTileType>(collection);

            let bounds = UVec3::ONE * 5;

            commands.spawn_scene(bsn! {
                Name("WFC World")
                Bounds<UVec3>({bounds})
                template_value(tile_set.clone())
                template_value(input.get_constraints::<WFCConstraintNeighbor3DCross>())
                Data [
                    {Data::from_bounds::<_, WFCTileTransformAxis3D, _, EditorTileType>(bounds, &tile_set, Some(|| bsn! {
                        Cell<WFCOutputViewMarker>
                    }))}
                ]
                Collapse
            });
        }

        Some(())
    });
}
