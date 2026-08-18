use crate::cell::Cell;
use avian3d::prelude::Collider;
use bevy::ecs::VariantDefaults;
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_input_context::<SelectMode>()
        .add_observer(add_select_mode)
        .add_observer(remove_select_mode)
        .add_observer(start_delete)
        .add_observer(start_move)
        .add_systems(
            Update,
            (update_move_indicator, move_indicator_gizmo).chain(),
        );
}

#[derive(InputAction)]
#[action_output(bool)]
struct Delete;

#[derive(InputAction)]
#[action_output(bool)]
struct Move;

#[derive(Component, Default, Clone)]
pub struct SelectMode;

#[derive(Component, Default, Clone)]
pub struct Selected;

#[derive(Component, Default, Clone)]
struct MoveIndicator;

#[derive(Component, Default, Clone, VariantDefaults)]
pub enum MoveIndicatorAxis {
    #[default]
    X,
    Y,
    Z,
}

impl MoveIndicatorAxis {
    pub fn as_vec3(&self) -> Vec3 {
        match self {
            MoveIndicatorAxis::X => Vec3::X,
            MoveIndicatorAxis::Y => Vec3::Y,
            MoveIndicatorAxis::Z => Vec3::Z,
        }
    }
}

fn add_select_mode(event: On<Add, SelectMode>, mut commands: Commands) {
    commands.entity(event.entity).insert(actions!(
        SelectMode[
            (Action::<Delete>::new(), bindings![KeyCode::Delete]),
            (Action::<Move>::new(), bindings![KeyCode::KeyM])
        ]
    ));
}

fn remove_select_mode(event: On<Remove, SelectMode>, mut commands: Commands) {
    commands
        .entity(event.entity)
        .despawn_related::<Actions<SelectMode>>();
}

fn start_delete(
    _: On<Start<Delete>>,
    mut commands: Commands,
    q_selected_cells: Query<Entity, With<Selected>>,
) {
    info!("Deleting selected cells");

    for selected_cell in q_selected_cells.iter() {
        commands.entity(selected_cell).despawn();
    }
}

fn start_move(
    _: On<Start<Move>>,
    mut commands: Commands,
    s_move_indicator: Option<Single<Entity, With<MoveIndicator>>>,
    q_selected_cells: Populated<&Transform, (With<Cell>, With<Selected>)>,
) {
    if let Some(move_indicator) = s_move_indicator {
        commands.entity(*move_indicator).despawn();
        return;
    }

    let len = q_selected_cells.iter().count();
    let average_pos = q_selected_cells
        .iter()
        .map(|transform| transform.translation)
        .reduce(|acc, cell| acc + cell)
        .unwrap()
        / len as f32;

    commands.spawn_scene(bsn! {
        MoveIndicator
        Transform {
            translation: {average_pos + Vec3::ONE * 0.5},
        }
        Children [
            MoveIndicatorAxis::X
            Transform {
                translation: Vec3 {
                    x: 0.5
                }
            }
            Collider::from(Cuboid::new(1., 0.2, 0.2)),
            MoveIndicatorAxis::Y
            Transform {
                translation: Vec3 {
                    y: 0.5
                }
            }
            Collider::from(Cuboid::new(0.2, 1., 0.2)),
            MoveIndicatorAxis::Z
            Transform {
                translation: Vec3 {
                    z: 0.5
                }
            }
            Collider::from(Cuboid::new(0.2, 0.2, 1.)),
        ]
    });
}

fn update_move_indicator(
    mut commands: Commands,
    s_move_indicator: Single<(Entity, &mut Transform), With<MoveIndicator>>,
    q_selected_cells: Query<&Transform, (With<Cell>, With<Selected>, Without<MoveIndicator>)>,
) {
    let (entity, mut transform) = s_move_indicator.into_inner();

    if q_selected_cells.is_empty() {
        commands.entity(entity).despawn();
        return;
    }

    let len = q_selected_cells.iter().count();
    let average_pos = q_selected_cells
        .iter()
        .map(|transform| transform.translation)
        .reduce(|acc, cell| acc + cell)
        .unwrap()
        / len as f32;

    transform.translation = average_pos + Vec3::ONE * 0.5;
}

fn move_indicator_gizmo(
    mut gizmos: Gizmos,
    s_move_indicator: Single<&Transform, With<MoveIndicator>>,
) {
    gizmos.axes(**s_move_indicator, 1.)
}