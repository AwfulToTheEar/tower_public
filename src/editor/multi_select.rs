use crate::general_controls::{GeneralControls, SelectedCell};
use crate::utils::select_cell;
use crate::world::MainCamera;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_enhanced_input::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_input_context::<MultiSelect>()
        .add_observer(add_general_controls)
        .add_observer(start_select)
        .add_observer(complete_select);
}

#[derive(InputAction)]
#[action_output(bool)]
struct Select;

#[derive(Component, Default, Clone)]
pub struct MultiSelect;

fn add_general_controls(event: On<Add, MultiSelect>, mut commands: Commands) {
    commands.entity(event.entity).insert(actions!(
        MultiSelect[
            (Action::<Select>::new(), bindings!(MouseButton::Left)),
        ]
    ));
}

fn start_select(
    _: On<Start<Select>>,
    mut commands: Commands,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    q_selected_cells: Query<Entity, With<SelectedCell>>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cursor_position) = s_window.cursor_position() else {
        return;
    };

    let Some(cell) = select_cell(camera, global_transform, cursor_position) else {
        return;
    };

    for selected_cell in q_selected_cells.iter() {
        commands.entity(selected_cell).despawn();
    }

    commands.spawn_scene(bsn! {
        Name("Selected Cell")
        Transform {
            translation: {cell},
        }
        SelectedCell
    });
}

fn complete_select(
    _: On<Complete<Select>>,
    mut commands: Commands,
    s_window: Single<&Window, With<PrimaryWindow>>,
    s_main_camera: Single<(&GlobalTransform, &Camera), With<MainCamera>>,
    s_start: Single<&Transform, With<SelectedCell>>,
) {
    let (global_transform, camera) = s_main_camera.into_inner();

    let Some(cursor_position) = s_window.cursor_position() else {
        return;
    };

    let Some(end) =
        select_cell(camera, global_transform, cursor_position).map(|cell| cell.as_ivec3())
    else {
        return;
    };

    let start = s_start.translation.as_ivec3();

    for x in end.x.min(start.x)..=end.x.max(start.x) {
        for z in end.z.min(start.z)..=end.z.max(start.z) {
            let vec = IVec3::new(x, 0, z);

            if start == vec {
                continue;
            }

            commands.spawn_scene(bsn! {
                Name("Selected Cell")
                Transform {
                    translation: {vec.as_vec3()},
                }
                SelectedCell
            });
        }
    }
}
