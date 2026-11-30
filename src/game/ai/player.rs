use crate::game::GameplaySystems;
use crate::game::ai::alert::GoToAlertAction;
use crate::game::ai::{AiSystems, UpdatePlannerNextFrame};
use crate::game::enemy::{
    Enemy, ObstacleBoundPointSensor, ObstacleBoundPointSensorOf, ObstacleBoundPointSensorRef,
    PerceivedPlayer, PerceivedPlayerOf, PerceivedPlayerSenor,
};
use crate::game::navigation::{MoveTowards, ObstacleBoundPoint, OcclusionFrom, OcclusionTo, Path};
use crate::{PausableSystems, Pause};
use avian3d::prelude::CollidingEntities;
use bevy::ecs::system::{RunSystemOnce, SystemId, SystemParam, SystemState};
use bevy::ecs::world::DeferredWorld;
use bevy::prelude::*;
use bevy_dogoap::prelude::*;
use moonshine_kind::{Instance, Kind};
use std::time::Duration;

pub fn plugin(app: &mut App) {
    app.add_observer(complete_hide_from_player_action)
        .add_systems(
            Update,
            (
                (
                    update_time_since_last_acquired_player_position,
                    update_perceived_player_sense,
                    handle_hide_from_player_action,
                )
                    .in_set(AiSystems),
                (update_time_when_last_acquired_player_position_on_pause,)
                    .in_set(GameplaySystems)
                    .run_if(in_state(Pause(true))),
            ),
        );

    register_components!(
        app,
        [TimeSinceLastAcquiredPlayerPosition, IsHiddenFromPlayer]
    );

    register_actions!(app, [HideFromPlayerAction]);
}

#[derive(Component, Reflect, Clone, Default, DatumComponent, Deref, DerefMut)]
#[reflect(Component, Default)]
pub struct TimeSinceLastAcquiredPlayerPosition(pub f64);

#[derive(Component, Reflect, Clone, Default, DatumComponent, Deref, DerefMut)]
#[reflect(Component, Default)]
pub struct IsHiddenFromPlayer(pub bool);

#[derive(Component, Reflect, Clone, Deref, DerefMut)]
#[reflect(Component)]
pub struct TimeWhenLastAcquiredPlayerPosition(pub Duration);

#[derive(Component, Reflect, Clone, Deref, DerefMut)]
#[reflect(Component)]
pub struct LastKnownPlayerPosition(pub Vec3);

#[derive(Component, Clone, Reflect, Default, ActionComponent)]
pub struct HideFromPlayerAction;

fn handle_hide_from_player_action(
    mut commands: Commands,
    mut q_enemies: Query<
        (
            Instance<Enemy>,
            &GlobalTransform,
            Option<&mut MoveTowards>,
            &PerceivedPlayer,
            &ObstacleBoundPointSensorRef,
        ),
        (Without<Path>, With<HideFromPlayerAction>),
    >,
    q_obstacle_bound_point_sensors: Query<&CollidingEntities, With<ObstacleBoundPointSensorOf>>,
    q_obstacle_bound_points: Query<(Instance<ObstacleBoundPoint>, &GlobalTransform)>,
    q_occlusions: Query<(&OcclusionFrom, &OcclusionTo)>,
) -> Result {
    for (enemy, transform, option_move_towards, perceived_player, obstacle_bound_point_sensor) in
        q_enemies.iter_mut()
    {
        let colliding_entities =
            q_obstacle_bound_point_sensors.get(obstacle_bound_point_sensor.entity())?;

        let mut bound_points_by_distance = q_obstacle_bound_points
            .iter()
            .flat_map(|(instance, other_transform)| {
                if !colliding_entities.contains(&instance.entity()) {
                    return None;
                }

                if !q_occlusions.iter().any(|(from, to)| {
                    from.0 == instance.entity() && to.0 == perceived_player.entity()
                }) {
                    return None;
                }

                if other_transform.translation().is_nan() {
                    return None;
                }

                Some((
                    instance,
                    transform
                        .translation()
                        .distance(other_transform.translation()),
                ))
            })
            .collect::<Vec<_>>();

        bound_points_by_distance
            .sort_by(|(_, distance), (_, other_distance)| distance.total_cmp(other_distance));

        let Some((point_instance, _)) = bound_points_by_distance.first() else {
            return Ok(());
        };

        let Some(move_towards) = option_move_towards else {
            commands
                .entity(enemy.entity())
                .insert(MoveTowards::Entity(point_instance.entity()))
                .remove::<Path>();
            return Ok(());
        };

        let MoveTowards::Entity(move_towards) = move_towards.into_inner() else {
            return Ok(());
        };

        if move_towards == &point_instance.entity() {
            return Ok(());
        }

        *move_towards = point_instance.entity();
        //commands.entity(actor.entity).remove::<Path>();
    }

    Ok(())
}

fn complete_hide_from_player_action(
    event: On<Remove<Path>>,
    mut commands: Commands,
    q_actors: Query<(), With<HideFromPlayerAction>>,
) {
    if q_actors.contains(event.entity) {
        commands
            .entity(event.entity)
            .remove::<HideFromPlayerAction>();
    }
}

fn update_perceived_player_sense(
    mut commands: Commands,
    q_actors: Query<
        (
            Entity,
            &LastKnownPlayerPosition,
            Option<&ObstacleBoundPointSensorRef>,
        ),
        Changed<LastKnownPlayerPosition>,
    >,
    mut q_perceived_player_senses: Query<&mut Transform, <PerceivedPlayerSenor as Kind>::Filter>,
) -> Result {
    for (actor, player_pos, perceived_player_sense) in q_actors.iter() {
        if let Some(mut perceived_player_sense) = perceived_player_sense
            .and_then(|sense| q_perceived_player_senses.get_mut(sense.entity()).ok())
        {
            perceived_player_sense.translation = player_pos.0;
            continue;
        }

        commands.spawn_scene(bsn! {
            PerceivedPlayerOf(actor)
            @ObstacleBoundPointSensor
            Transform {
                translation: {player_pos.0},
            }
        });
    }

    Ok(())
}

fn update_time_since_last_acquired_player_position(
    mut q_actors: Query<(
        &mut TimeSinceLastAcquiredPlayerPosition,
        &TimeWhenLastAcquiredPlayerPosition,
    )>,
    time: Res<Time>,
) {
    for (mut time_since, time_when) in q_actors.iter_mut() {
        time_since.0 = (time.elapsed() - time_when.0).as_secs_f64();
    }
}

fn update_time_when_last_acquired_player_position_on_pause(
    mut q_actors: Query<(
        &TimeSinceLastAcquiredPlayerPosition,
        &mut TimeWhenLastAcquiredPlayerPosition,
    )>,
    time: Res<Time>,
) {
    for (time_since, mut time_when) in q_actors.iter_mut() {
        time_when.0 = (time.elapsed() - Duration::from_secs_f64(time_since.0));
    }
}
