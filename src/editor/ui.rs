use crate::general_controls::{ControlMode, SelectType};
use crate::module::Module;
use crate::multi_select::MultiSelectType;
use crate::preview::{Preview, SelectedPreview};
use crate::world::{GroundPlain, MainCamera};
use bevy::camera::Viewport;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_inspector_egui::bevy_egui::{EguiContexts, EguiPrimaryContextPass};
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::{LayerId, Ui, UiBuilder};
use enum_iterator::all;
use std::collections::HashMap;
use wfc::prelude::{WFCInputTile, WFCTile, WFCTileRotation, WFCTileTransformAxis3D, WithWFCType};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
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
    )
    .init_resource::<EguiViewport>();
}

#[derive(Resource, Default)]
struct EguiViewport {
    ui: Option<Ui>,
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
}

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
    s_window: Single<&mut Window, With<PrimaryWindow>>,
    q_previews: Query<(Entity, &Preview, Has<SelectedPreview>)>,
    q_selected_previews: Query<(Entity, &Preview), With<SelectedPreview>>,
    contexts: EguiContexts,
    mut selected_axes: Local<HashMap<Entity, WFCTileTransformAxis3D>>,
) {
    let Some(viewport_ui) = viewport.ui.as_mut() else {
        return;
    };

    let mut left = egui::Panel::left("left_panel")
        .resizable(true)
        .show_inside(viewport_ui, |ui| {
            ui.label("Modules:");
            ui.separator();
            ui.vertical_centered(|ui| {
                let res = ui.selectable_label(q_selected_previews.is_empty(), "Anything");

                if res.clicked() {
                    for (entity, _) in q_selected_previews.iter() {
                        commands.entity(entity).remove::<SelectedPreview>();
                    }
                }
            });

            egui::ScrollArea::vertical()
                .id_salt("modules")
                .max_height(300.)
                .show(ui, |ui| {
                    egui::Grid::new("preview grid").show(ui, |ui| {
                        for (index, (entity, preview, is_selected)) in q_previews.iter().enumerate()
                        {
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
                                    if is_selected {
                                        commands.entity(entity).remove::<SelectedPreview>();
                                        return;
                                    }

                                    commands.entity(entity).insert(SelectedPreview);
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
                    for (entity, Preview { module, .. }) in q_selected_previews.iter() {
                        ui.label(match &module {
                            Module::Tile(WithWFCType(tile_type, _)) => tile_type,
                            Module::PossibleTile(WithWFCType(tile_type, _)) => tile_type,
                        });
                        ui.horizontal(|ui| {
                            ui.disable();
                            ui.selectable_label(matches!(module, Module::Tile(_)), "Tile");
                            ui.selectable_label(
                                matches!(module, Module::PossibleTile(_)),
                                "PossibleTile",
                            );
                        });
                        ui.label("Axis");
                        let selected_axis = selected_axes
                            .get(&entity)
                            .map(|axis| axis.clone())
                            .unwrap_or(WFCTileTransformAxis3D::default());
                        ui.horizontal(|ui| {
                            for axis in all::<WFCTileTransformAxis3D>() {
                                let active_axis = match module {
                                    Module::Tile(WithWFCType(_, tile)) => {
                                        tile.0.clone().into_keys().collect::<Vec<_>>()
                                    }
                                    Module::PossibleTile(WithWFCType(_, possible_tile)) => {
                                        possible_tile.0.clone().into_keys().collect::<Vec<_>>()
                                    }
                                };

                                if !active_axis.contains(&axis) {
                                    continue;
                                }

                                let res = ui
                                    .selectable_label(selected_axis == axis, format!("{:?}", axis));

                                if (res.clicked()) {
                                    selected_axes.insert(entity, axis);
                                }
                            }
                        });
                        ui.label("Transform");
                        ui.vertical(|ui| {
                            ui.disable();
                            match module.clone() {
                                Module::Tile(WithWFCType(_, tile)) => {
                                    let Some(transform) = tile.0.get(&selected_axis) else {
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
                                }
                                Module::PossibleTile(WithWFCType(_, possible_tile)) => {
                                    let Some(transform) = possible_tile.0.get(&selected_axis)
                                    else {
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
                                }
                            };
                        });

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
    mut viewport: ResMut<EguiViewport>,
    window: Single<&mut Window, With<PrimaryWindow>>,
) {
    let Some(viewport_ui) = viewport.ui.as_mut() else {
        return;
    };

    let mut right = egui::Panel::right("right_panel")
        .resizable(true)
        .show_inside(viewport_ui, |ui| {
            ui.label("Right resizeable panel");
            ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::hover());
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
    window: Single<&mut Window, With<PrimaryWindow>>,
) {
    let Some(viewport_ui) = viewport.ui.as_mut() else {
        return;
    };

    let mut bottom = egui::Panel::bottom("bottom_panel")
        .resizable(true)
        .show_inside(viewport_ui, |ui| {
            ui.label("Bottom resizeable panel");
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
