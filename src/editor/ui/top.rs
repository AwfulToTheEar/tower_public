use crate::general_controls::{ControlMode, SelectType};
use crate::multi_select::MultiSelectType;
use crate::ui::EguiViewport;
use crate::world::GroundPlain;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_inspector_egui::egui;
use bevy_inspector_egui::egui::Ui;
use enum_iterator::all;
use crate::ui::tiles::Pane;

pub fn setup_top(
    (InMut(ui), InMut(pane)): (InMut<Ui>, InMut<Pane>),
    current_control_mode: Res<State<ControlMode>>,
    mut next_control_mode: ResMut<NextState<ControlMode>>,
    current_select_type: Res<State<SelectType>>,
    mut next_select_type: ResMut<NextState<SelectType>>,
    current_multi_select_type: Option<Res<State<MultiSelectType>>>,
    mut next_multi_select_type: Option<ResMut<NextState<MultiSelectType>>>,
    current_ground_plain: Res<State<GroundPlain>>,
    mut next_ground_plain: ResMut<NextState<GroundPlain>>,
) {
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
    //ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::hover());
}
