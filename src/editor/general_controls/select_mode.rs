use crate::cell::Cell;
use avian3d::prelude::Collider;
use bevy::ecs::VariantDefaults;
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;
use std::marker::PhantomData;

pub fn plugin_general(app: &mut App) {
    app.add_input_context::<SelectMode>()
        .add_observer(add_select_mode)
        .add_observer(remove_select_mode);
}

pub fn plugin<M: Send + Sync + 'static + Clone + Default + Unpin>(app: &mut App) {
    app.add_observer(start_delete::<M>)
        .add_observer(start_move::<M>)
        .add_systems(
            Update,
            (update_move_indicator::<M>, move_indicator_gizmo::<M>).chain(),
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
struct MoveIndicator<M>(PhantomData<M>);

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

fn start_delete<M: Send + Sync + 'static>(
    _: On<Start<Delete>>,
    mut commands: Commands,
    q_selected_cells: Query<Entity, (With<Cell<M>>, With<Selected>)>,
) {
    for selected_cell in q_selected_cells.iter() {
        commands.entity(selected_cell).despawn();
    }
}

fn start_move<M: Send + Sync + 'static + Clone + Default + Unpin>(
    _: On<Start<Move>>,
    mut commands: Commands,
    s_move_indicator: Option<Single<Entity, With<MoveIndicator<M>>>>,
    q_selected_cells: Populated<&Transform, (With<Cell<M>>, With<Selected>)>,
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
        MoveIndicator<M>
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

fn update_move_indicator<M: Send + Sync + 'static>(
    mut commands: Commands,
    s_move_indicator: Single<(Entity, &mut Transform), With<MoveIndicator<M>>>,
    q_selected_cells: Query<&Transform, (With<Cell<M>>, With<Selected>, Without<MoveIndicator<M>>)>,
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

fn move_indicator_gizmo<M: Send + Sync + 'static>(
    mut gizmos: Gizmos,
    s_move_indicator: Single<&Transform, With<MoveIndicator<M>>>,
) {
    gizmos.axes(**s_move_indicator, 1.)
}
