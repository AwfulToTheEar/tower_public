use std::collections::HashSet;
use crate::navigation::{MoveTowards, ObstacleBoundPoint, Occluded, Path};
use crate::player::Player;
use avian3d::prelude::LockedAxes;
use bevy::prelude::*;
use enum_iterator::Sequence;
use crate::octree::Tree;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        enemy_move_towards_closest_occluded_obstacle_bound_point.run_if(resource_exists::<Tree>),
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
    tree: Res<Tree>,
    _: Single<(), (Changed<Transform>, With<Player>)>,
    mut q_enemys: Query<(Entity, &GlobalTransform, Option<&mut MoveTowards>), With<Enemy>>,
    q_obstacle_bound_points: Query<
        (Entity, &GlobalTransform),
        (With<ObstacleBoundPoint>, With<Occluded>),
    >,
    q_transforms: Query<&GlobalTransform>
) {
    for (entity, transform, option_move_towards) in q_enemys.iter_mut() {
        let sphere = BoundingSphere::new(
            (transform.translation()
                - q_transforms.get(tree.root)
                .unwrap()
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
            .sort_by(|(_, distance), (_, other_distance)| distance.total_cmp(&other_distance));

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
