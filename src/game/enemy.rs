use std::collections::HashSet;
use crate::game::navigation::{MoveTowards, ObstacleBoundPoint, Occluded, Path};
use crate::game::player::Player;
use avian3d::prelude::LockedAxes;
use bevy::prelude::*;
use crate::game::GameplaySystems;
use crate::game::octree::Tree;
use crate::PausableSystems;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        enemy_move_towards_closest_occluded_obstacle_bound_point.in_set(GameplaySystems).in_set(PausableSystems),
    );
}

#[derive(Component, Default, Clone, Reflect)]
#[reflect(Component)]
#[type_path = "api"]
#[require(LockedAxes::ROTATION_LOCKED)]
pub struct Enemy;

fn enemy_move_towards_player(
    enemy: On<Add<Enemy>>,
    mut commands: Commands,
    s_player: Single<Entity, With<Player>>,
) {
    commands
        .entity(enemy.entity)
        .insert(MoveTowards(s_player.entity()));
}

fn enemy_move_towards_closest_occluded_obstacle_bound_point(
    mut commands: Commands,
    s_tree: Single<(&GlobalTransform, &Tree)>,
    _: Single<(), (Changed<Transform>, With<Player>)>,
    mut q_enemys: Query<(Entity, &GlobalTransform, Option<&mut MoveTowards>), With<Enemy>>,
    q_obstacle_bound_points: Query<
        (Entity, &GlobalTransform),
        (With<ObstacleBoundPoint>, With<Occluded>),
    >,
) {
    let (tree_transform, tree) = s_tree.into_inner();

    for (entity, transform, option_move_towards) in q_enemys.iter_mut() {
        let sphere = BoundingSphere::new(
            (transform.translation()
                - tree_transform
                .translation())
                * tree.detail() as f32,
            20. * tree.detail() as f32,
        );

        let elements = tree
            .data()
            .intersect(&sphere)
            .into_iter()
            .flat_map(|id| Some(tree.data().get_element(id)?.entity))
            .collect::<HashSet<_>>();

        let mut bound_points_by_distance = q_obstacle_bound_points
            .iter()
            .flat_map(|(entity, other_transform)| {
                if !elements.contains(&entity) {
                    return None;
                }

                if other_transform.translation().is_nan() {
                    return None;
                }

                Some((
                    entity,
                    transform
                        .translation()
                        .distance(other_transform.translation()),
                ))
            })
            .collect::<Vec<_>>();

        bound_points_by_distance
            .sort_by(|(_, distance), (_, other_distance)| distance.total_cmp(other_distance));

        let Some((point_entity, _)) = bound_points_by_distance.first() else {
            continue;
        };

        let Some(mut move_towards) = option_move_towards else {
            commands
                .entity(entity)
                .insert(MoveTowards(*point_entity))
                .remove::<Path>();
            continue;
        };

        if move_towards.0 == *point_entity {
            continue;
        }

        move_towards.0 = *point_entity;
        commands.entity(entity).remove::<Path>();
    }
}
