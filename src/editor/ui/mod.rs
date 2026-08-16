mod tiles;

use crate::cell::{Cell, Modules, Overwrite};
use crate::general_controls::{ControlMode, SelectType};
use crate::multi_select::MultiSelectType;
use crate::preview::{Preview, SelectedBuildPreview, SelectedSelectPreview};
use crate::select_mode::Selected;
use crate::ui::tiles::{EguiTree, TreeBehaviour};
use crate::world::{GroundPlain, MainCamera};
use bevy::asset::AssetPath;
use bevy::asset::uuid::Uuid;
use bevy::camera::{RenderTarget, Viewport};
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

pub(crate) fn plugin(app: &mut App) {
    app.add_plugins(tiles::plugin)
        .init_resource::<EguiViewport>()
        .init_resource::<EguiTree>()
        .add_systems(
            EguiPrimaryContextPass,
            (
                setup_ui,
                setup_left,
                setup_right,
                setup_top,
                setup_bottom,
                resize_viewport,
            )
                .chain(),
        );
}

#[derive(Resource, Default)]
struct EguiViewport {
    ui: Option<Ui>,
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
}

#[derive(Resource, SettingsGroup, Reflect, Default)]
#[reflect(Resource, SettingsGroup, Default)]
pub struct FilePath(pub String);

fn setup_ui(mut contexts: EguiContexts, mut egui_viewport: ResMut<EguiViewport>) -> Result {
    let ctx = contexts.ctx_mut()?;

    egui_viewport.ui = Some(Ui::new(
        ctx.clone(),
        "viewport".into(),
        UiBuilder::new()
            .layer_id(LayerId::background())
            .max_rect(ctx.viewport_rect()),
    ));

    Ok(())
}

fn setup_left(
    mut commands: Commands,
    mut viewport: ResMut<EguiViewport>,
    control_mode: Res<State<ControlMode>>,
    s_window: Single<&mut Window, With<PrimaryWindow>>,
    q_previews: Query<(
        Entity,
        &Preview,
        Has<SelectedBuildPreview>,
        Has<SelectedSelectPreview>,
    )>,
    q_selected_build_previews: Query<(Entity, &Preview), With<SelectedBuildPreview>>,
    q_selected_select_previews: Query<(Entity, &Preview), With<SelectedSelectPreview>>,
    q_selected_cells: Query<(Entity, Option<&Modules>), (With<Cell>, With<Selected>)>,
    contexts: EguiContexts,
    mut selected_axes: Local<HashMap<Entity, Vec<WFCTileTransformAxis3D>>>,
    mut overwrite: Local<bool>,
) {
    let Some(viewport_ui) = viewport.ui.as_mut() else {
        return;
    };

    let mut left = egui::Panel::left("left_panel")
        .resizable(true)
        .show_inside(viewport_ui, |ui| {
            if q_selected_cells.is_empty() && control_mode.get() == &ControlMode::Select {
                ui.label("Select a cell to edit");
                return;
            }

            if let Some((_, first_module)) = q_selected_cells.iter().next()
                && q_selected_cells
                    .iter()
                    .any(|(_, modules)| modules != first_module)
            {
                ui.label("Selected cells have different modules");
                ui.vertical_centered(|ui| {
                    ui.checkbox(&mut *overwrite, "Overwrite");
                });

                if !*overwrite {
                    return;
                }
            }

            ui.label("Modules:");
            ui.separator();
            ui.vertical_centered(|ui| {
                let selected_previews = match **control_mode {
                    ControlMode::Build => q_selected_build_previews.iter().collect::<Vec<_>>(),
                    ControlMode::Select => q_selected_select_previews.iter().collect::<Vec<_>>(),
                };

                let res = ui.selectable_label(selected_previews.is_empty(), "Anything");

                if res.clicked() {
                    if *overwrite {
                        for (entity, _) in q_selected_cells.iter() {
                            commands.entity(entity).insert(Overwrite);
                        }

                        *overwrite = false;
                    }

                    for (entity, _) in selected_previews {
                        match **control_mode {
                            ControlMode::Build => {
                                commands.entity(entity).remove::<SelectedBuildPreview>();
                            }
                            ControlMode::Select => {
                                commands.entity(entity).remove::<SelectedSelectPreview>();
                            }
                        };
                    }
                }
            });

            egui::ScrollArea::vertical()
                .id_salt("modules")
                .max_height(300.)
                .show(ui, |ui| {
                    egui::Grid::new("preview grid").show(ui, |ui| {
                        for (index, (entity, preview, is_build_selected, is_select_selected)) in
                            q_previews.iter().enumerate()
                        {
                            let is_selected = match **control_mode {
                                ControlMode::Build => is_build_selected,
                                ControlMode::Select => is_select_selected,
                            };

                            let preview_texture_id = contexts.image_id(&preview.image).unwrap();

                            ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                                let res = ui.selectable_label(
                                    is_selected,
                                    if is_selected { "Selected" } else { "Select" },
                                );

                                ui.image(egui::load::SizedTexture::new(
                                    preview_texture_id,
                                    egui::vec2(100., 100.),
                                ));

                                if res.clicked() {
                                    if *overwrite {
                                        for (entity, _) in q_selected_cells.iter() {
                                            commands.entity(entity).insert(Overwrite);
                                        }

                                        *overwrite = false;
                                    }

                                    if is_selected {
                                        match **control_mode {
                                            ControlMode::Build => commands
                                                .entity(entity)
                                                .remove::<SelectedBuildPreview>(),
                                            ControlMode::Select => commands
                                                .entity(entity)
                                                .remove::<SelectedSelectPreview>(
                                            ),
                                        };
                                        return;
                                    }

                                    match **control_mode {
                                        ControlMode::Build => {
                                            commands.entity(entity).insert(SelectedBuildPreview);
                                        }
                                        ControlMode::Select => {
                                            commands.entity(entity).insert(SelectedSelectPreview);
                                        }
                                    };
                                }
                            });

                            if (index + 1) % 2 == 0 {
                                ui.end_row();
                            }
                        }
                    });
                });

            if q_previews.is_empty() {
                return;
            }

            ui.add_space(10.);

            ui.label("Selected Modules:");
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt("selected_modules")
                .show(ui, |ui| {
                    let selected_previews = match **control_mode {
                        ControlMode::Build => q_selected_build_previews.iter().collect::<Vec<_>>(),
                        ControlMode::Select => {
                            q_selected_select_previews.iter().collect::<Vec<_>>()
                        }
                    };

                    for (entity, Preview { module, .. }) in selected_previews {
                        ui.label(module.0.clone());
                        ui.horizontal(|ui| {
                            ui.disable();
                            ui.selectable_label(
                                matches!(module.1, WFCTile::Concrete(_)),
                                "Concrete",
                            );
                            ui.selectable_label(
                                matches!(module.1, WFCTile::Possible(_)),
                                "Possible",
                            );
                        });

                        if let WFCTile::Possible(tile) = module.1.clone() {
                            ui.add_space(10.);
                            ui.horizontal(|ui| {
                                ui.disable();
                                ui.selectable_label(
                                    matches!(tile, WFCPossibleTile::Settings(_)),
                                    "Settings",
                                );
                                ui.selectable_label(
                                    matches!(tile, WFCPossibleTile::Concrete(_)),
                                    "List",
                                );
                            });
                        }

                        ui.add_space(10.);

                        if let WFCTile::Possible(WFCPossibleTile::Settings(settings)) =
                            module.1.clone()
                        {
                            let selected_axis = selected_axes
                                .get(&entity)
                                .map(|vec| {
                                    vec.get(0)
                                        .cloned()
                                        .unwrap_or(WFCTileTransformAxis3D::default())
                                })
                                .unwrap_or(WFCTileTransformAxis3D::default());

                            ui.label("Axis");
                            ui.horizontal(|ui| {
                                for axis in all::<WFCTileTransformAxis3D>() {
                                    let active_axis =
                                        settings.clone().into_keys().collect::<HashSet<_>>();

                                    if !active_axis.contains(&axis) {
                                        continue;
                                    }

                                    let res = ui.selectable_label(
                                        selected_axis == axis,
                                        format!("{:?}", axis),
                                    );

                                    if (res.clicked()) {
                                        selected_axes.insert(entity, vec![axis]);
                                    }
                                }
                            });

                            ui.label("Transform");
                            ui.vertical(|ui| {
                                ui.disable();

                                let Some(transform) = settings.get(&selected_axis) else {
                                    return;
                                };
                                ui.selectable_label(transform.mirrorable, "Mirrorable");
                                ui.horizontal(|ui| {
                                    for rotation in all::<WFCTileRotation>() {
                                        ui.selectable_label(
                                            transform.rotations.contains(&rotation),
                                            format!("{:?}", rotation),
                                        );
                                    }
                                });
                            });

                            ui.separator();

                            continue;
                        }

                        let concrete_tiles;

                        if let WFCTile::Concrete(tile) = module.1.clone() {
                            concrete_tiles = vec![tile];
                        } else if let WFCTile::Possible(WFCPossibleTile::Concrete(concrete)) =
                            module.1.clone()
                        {
                            concrete_tiles = concrete.clone();
                        } else {
                            unreachable!();
                        }

                        for (index, concrete_tile) in concrete_tiles.iter().enumerate() {
                            let selected_axis = selected_axes
                                .get(&entity)
                                .map(|vec| {
                                    vec.get(index)
                                        .cloned()
                                        .unwrap_or(WFCTileTransformAxis3D::default())
                                })
                                .unwrap_or(WFCTileTransformAxis3D::default());

                            ui.label("Axis");
                            ui.horizontal(|ui| {
                                for axis in all::<WFCTileTransformAxis3D>() {
                                    let active_axis =
                                        concrete_tile.0.clone().into_keys().collect::<HashSet<_>>();

                                    if !active_axis.contains(&axis) {
                                        continue;
                                    }

                                    let res = ui.selectable_label(
                                        selected_axis == axis,
                                        format!("{:?}", axis),
                                    );

                                    if (res.clicked()) {
                                        let Some(vec) = selected_axes.get_mut(&entity) else {
                                            let mut vec =
                                                vec![WFCTileTransformAxis3D::default(); index];
                                            vec.insert(index, axis);
                                            selected_axes.insert(entity, vec);
                                            continue;
                                        };

                                        vec.insert(index, axis);
                                    }
                                }
                            });

                            ui.label("Transform");
                            ui.vertical(|ui| {
                                ui.disable();
                                let Some(transform) = concrete_tile.0.get(&selected_axis) else {
                                    return;
                                };
                                ui.selectable_label(transform.mirrored, "Mirrored");
                                ui.horizontal(|ui| {
                                    for rotation in all::<WFCTileRotation>() {
                                        ui.selectable_label(
                                            transform.rotation == rotation,
                                            format!("{:?}", rotation),
                                        );
                                    }
                                });
                            });
                            ui.add_space(10.);
                        }

                        ui.separator();
                    }
                });

            ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::hover());
        })
        .response
        .rect
        .width();

    left *= s_window.scale_factor();

    viewport.left = left;
}

fn setup_right(
    mut commands: Commands,
    mut viewport: ResMut<EguiViewport>,
    window: Single<&mut Window, With<PrimaryWindow>>,
    q_inputs: Query<(&Transform, &WFCInputTile<WFCTileTransformAxis3D>)>,
    mut file_path: ResMut<FilePath>,
) {
    let Some(viewport_ui) = viewport.ui.as_mut() else {
        return;
    };

    let mut right = egui::Panel::right("right_panel")
        .resizable(true)
        .show_inside::<Result>(viewport_ui, |ui| {
            ui.label("File");
            ui.separator();
            ui.text_edit_singleline(&mut file_path.0);
            let res = ui.button("Save");

            if res.clicked() {
                commands.queue(SaveSettingsSync::IfChanged);

                let mut file = File::create(
                    Path::new("assets/")
                        .join(AssetPath::from(format!("{}.input.ron", file_path.0)).path()),
                )?;

                let input_tiles = q_inputs
                    .iter()
                    .map(|(transform, input)| (transform.translation.as_ivec3(), input.clone()))
                    .collect::<HashMap<_, _>>();

                let res = file.write_all(to_string(&WFCInput::from(input_tiles))?.as_bytes());
            }

            ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::hover());

            Ok(())
        })
        .response
        .rect
        .width();

    right *= window.scale_factor();

    viewport.right = right;
}

fn setup_top(
    mut viewport: ResMut<EguiViewport>,
    current_control_mode: Res<State<ControlMode>>,
    mut next_control_mode: ResMut<NextState<ControlMode>>,
    current_select_type: Res<State<SelectType>>,
    mut next_select_type: ResMut<NextState<SelectType>>,
    current_multi_select_type: Option<Res<State<MultiSelectType>>>,
    mut next_multi_select_type: Option<ResMut<NextState<MultiSelectType>>>,
    current_ground_plain: Res<State<GroundPlain>>,
    mut next_ground_plain: ResMut<NextState<GroundPlain>>,
    window: Single<&mut Window, With<PrimaryWindow>>,
) {
    let Some(viewport_ui) = viewport.ui.as_mut() else {
        return;
    };

    let mut top = egui::Panel::top("top_panel")
        .resizable(true)
        .show_inside(viewport_ui, |ui| {
            ui.horizontal(|ui| {
                for control_mode in all::<ControlMode>() {
                    let res = ui.selectable_label(
                        **current_control_mode == control_mode,
                        format!("{:?}", control_mode),
                    );
                    if (res.clicked()) {
                        next_control_mode.set(control_mode)
                    }
                }
                ui.separator();
                for select_type in all::<SelectType>() {
                    let res = ui.selectable_label(
                        **current_select_type == select_type,
                        format!("{:?}", select_type,),
                    );
                    if (res.clicked()) {
                        next_select_type.set(select_type)
                    }
                }
                if let Some(current_multi_select_type) = current_multi_select_type {
                    for multi_select_type in all::<MultiSelectType>() {
                        let res = ui.selectable_label(
                            **current_multi_select_type == multi_select_type,
                            format!("{:?}", multi_select_type),
                        );
                        if (res.clicked()) {
                            next_multi_select_type
                                .as_mut()
                                .unwrap()
                                .set(multi_select_type)
                        }
                    }
                }
                ui.separator();
                for ground_plain in all::<GroundPlain>() {
                    let res = ui.selectable_label(
                        **current_ground_plain == ground_plain,
                        format!("{:?}", ground_plain),
                    );
                    if (res.clicked()) {
                        next_ground_plain.set(ground_plain)
                    }
                }
            });
            ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::hover());
        })
        .response
        .rect
        .height();

    top *= window.scale_factor();

    viewport.top = top;
}

fn setup_bottom(
    mut viewport: ResMut<EguiViewport>,
    mut tree: ResMut<EguiTree>,
    window: Single<&mut Window, With<PrimaryWindow>>,
) {
    let Some(viewport_ui) = viewport.ui.as_mut() else {
        return;
    };

    let mut bottom = egui::Panel::bottom("bottom_panel")
        //.resizable(true)
        .max_size(300.)
        .show_inside(viewport_ui, |ui| {
            ui.label("Bottom resizeable panel");

            let mut tree_behaviour = TreeBehaviour;

            tree.0.ui(&mut tree_behaviour, ui);

            ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::hover());
        })
        .response
        .rect
        .height();

    bottom *= window.scale_factor();

    viewport.bottom = bottom;
}

fn resize_viewport(
    viewport: Res<EguiViewport>,
    window: Single<&mut Window, With<PrimaryWindow>>,
    mut camera: Single<&mut Camera, With<MainCamera>>,
) {
    if viewport.ui.is_none() {
        return;
    }

    let EguiViewport {
        left,
        right,
        top,
        bottom,
        ..
    } = *viewport;

    let pos = UVec2::new(left as u32, top as u32);
    let size = UVec2::new(window.physical_width(), window.physical_height())
        - pos
        - UVec2::new(right as u32, bottom as u32);

    camera.viewport = Some(Viewport {
        physical_position: pos,
        physical_size: size,
        ..default()
    });
}
