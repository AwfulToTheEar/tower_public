use crate::cell::{Cell, Modules, Overwrite};
use crate::general_controls::ControlMode;
use crate::preview::{Preview, SelectedBuildPreview, SelectedSelectPreview};
use crate::select_mode::Selected;
use crate::ui::EguiViewport;
use bevy::prelude;
use bevy::prelude::{Commands, Entity, Has, In, InMut, Local, Query, Res, ResMut, Single, State, Window, With, World};
use bevy::window::PrimaryWindow;
use bevy_inspector_egui::bevy_egui::EguiContexts;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::Ui;
use enum_iterator::all;
use std::collections::{HashMap, HashSet};
use bevy::ecs::system::RunSystemError;
use wfc::prelude::{WFCPossibleTile, WFCTile, WFCTileRotation, WFCTileTransformAxis3D};
use crate::ui::tiles::{build_pane_ui, Pane, PaneBuilder};

#[derive(Clone)]
pub struct ModuleSettings;

impl PaneBuilder for ModuleSettings {
    fn setup_pane(&self, world: &mut World, ui: &mut Ui, pane: &mut Pane) -> bevy::prelude::Result<(), RunSystemError> {
        build_pane_ui(setup_module_settings, world, ui, pane)?;
        Ok(())
    }
}

pub fn setup_module_settings(
    (InMut(ui), InMut(pane)): (InMut<Ui>, InMut<Pane>),
    mut commands: Commands,
    control_mode: Res<State<ControlMode>>,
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
    ui.push_id("left_panel", |ui| {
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

                            let max_rect = ui.max_rect();

                            let elements = (max_rect.max - max_rect.min).x as usize / (100 + ui.spacing().item_spacing.x as usize);

                            if (index + 1) % elements.max(1) == 0 {
                                ui.end_row();
                            }
                        }
                    });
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
                    ControlMode::Select => q_selected_select_previews.iter().collect::<Vec<_>>(),
                };

                for (entity, Preview { module, .. }) in selected_previews {
                    ui.label(module.0.clone());
                    ui.horizontal(|ui| {
                        ui.disable();
                        ui.selectable_label(matches!(module.1, WFCTile::Concrete(_)), "Concrete");
                        ui.selectable_label(matches!(module.1, WFCTile::Possible(_)), "Possible");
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

                    if let WFCTile::Possible(WFCPossibleTile::Settings(settings)) = module.1.clone()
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

                                let res = ui
                                    .selectable_label(selected_axis == axis, format!("{:?}", axis));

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

                                let res = ui
                                    .selectable_label(selected_axis == axis, format!("{:?}", axis));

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
    });
}
