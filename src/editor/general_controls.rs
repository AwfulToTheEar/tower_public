use crate::flycam::FlyCam;
use crate::multi_select::MultiSelect;
use crate::single_select::SingleSelect;
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_input_context::<GeneralControls>()
        .add_observer(add_general_controls)
        .add_observer(activate_fly_cam)
        .add_observer(deactivate_fly_cam)
        .add_observer(activate_multi_select)
        .add_observer(deactivate_multi_select)
        .add_systems(Update, mark_selected_cells);
}

#[derive(InputAction)]
#[action_output(bool)]
struct ToggleFlyCam;

#[derive(InputAction)]
#[action_output(bool)]
struct ToggleSelectType;

#[derive(SceneComponent, Default, Clone)]
pub struct GeneralControls;

impl GeneralControls {
    fn scene() -> impl Scene {
        bsn! {
            Name("General Controls")
            FlyCam
            template_value(ContextActivity::<FlyCam>::INACTIVE)
            SingleSelect
            MultiSelect
            template_value(ContextActivity::<MultiSelect>::INACTIVE)
        }
    }
}

#[derive(Component, Default, Clone)]
pub struct SelectedCell;

fn add_general_controls(event: On<Add, GeneralControls>, mut commands: Commands) {
    commands.entity(event.entity).insert(actions!(
        GeneralControls[
            (Action::<ToggleSelectType>::new(), bindings!(KeyCode::ShiftLeft, KeyCode::ShiftRight)),
            (Action::<ToggleFlyCam>::new(), bindings!(MouseButton::Right)),
        ]
    ));
}

fn activate_fly_cam(event: On<Start<ToggleFlyCam>>, mut commands: Commands) {
    commands
        .entity(event.context)
        .insert(ContextActivity::<FlyCam>::ACTIVE);
}

fn deactivate_fly_cam(event: On<Complete<ToggleFlyCam>>, mut commands: Commands) {
    commands
        .entity(event.context)
        .insert(ContextActivity::<FlyCam>::INACTIVE);
}

fn activate_multi_select(event: On<Start<ToggleSelectType>>, mut commands: Commands) {
    commands
        .entity(event.context)
        .insert(ContextActivity::<MultiSelect>::ACTIVE)
        .insert(ContextActivity::<SingleSelect>::INACTIVE);
}

fn deactivate_multi_select(event: On<Complete<ToggleSelectType>>, mut commands: Commands) {
    commands
        .entity(event.context)
        .insert(ContextActivity::<SingleSelect>::ACTIVE)
        .insert(ContextActivity::<MultiSelect>::INACTIVE);
}

fn mark_selected_cells(
    q_selected_cells: Query<&Transform, With<SelectedCell>>,
    mut gizmos: Gizmos,
) {
    for transform in q_selected_cells.iter() {
        gizmos.cube(
            Transform::from_translation(transform.translation + Vec3::ONE * 0.5),
            Color::BLACK,
        );
    }
}
