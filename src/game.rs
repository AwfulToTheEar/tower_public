use crate::{AppSystems, PausableSystems};
use avian3d::prelude::{CollidingEntities, PhysicsLayer};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_observer(despawn_link)
        .add_systems(
            Update,
            (
                (despawn_after_done, despawn_on_collision, despawn_next_tick).in_set(AppSystems::Update),
                tick_despawn_after.in_set(AppSystems::TickTimers),
            )
                .in_set(PausableSystems),
        );
}

#[derive(PhysicsLayer, Default)]
pub enum GameLayer {
    #[default]
    Default, // Layer 0 - the default layer that objects are assigned to
    Player,
    Obstacles,
    Ground,
}

#[derive(Component, Clone)]
pub struct DespawnAfter(pub Timer);

impl Default for DespawnAfter {
    fn default() -> Self {
        Self(Timer::from_seconds(1., TimerMode::Once))
    }
}

#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
pub struct DespawnOnCollision;

#[derive(Component, Default, Clone)]
pub struct DespawnNextTick;

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
pub struct DespawnLink(pub Entity);

fn despawn_on_collision(
    mut commands: Commands,
    q_collidables: Query<&CollidingEntities>,
    q_despawn_on_collision: Query<Entity, With<DespawnOnCollision>>,
) {
    for colliding_entities in q_collidables.iter() {
        for entity in q_despawn_on_collision.iter() {
            if colliding_entities.0.contains(&entity) {
                commands.entity(entity).despawn();
            }
        }
    }
}

fn despawn_after_done(mut commands: Commands, q_despawn_after: Query<(Entity, &DespawnAfter)>) {
    for (entity, despawn_after) in q_despawn_after.iter() {
        if !despawn_after.0.is_finished() {
            continue;
        }

        commands.entity(entity).despawn()
    }
}

fn tick_despawn_after(mut q_despawn_after: Query<&mut DespawnAfter>, time: Res<Time>) {
    for mut despawn_after in q_despawn_after.iter_mut() {
        despawn_after.0.tick(time.delta());
    }
}

fn despawn_link(
    link: On<Despawn<DespawnLink>>,
    mut commands: Commands,
    q_despawn_links: Query<&DespawnLink>,
) {
    let link_target = q_despawn_links.get(link.entity).unwrap();

    commands.entity(link_target.0).try_despawn();
}

pub fn despawn_next_tick(
    mut commands: Commands,
    q_despawn_next_ticks: Query<Entity, With<DespawnNextTick>>,
) {
    for entity in q_despawn_next_ticks.iter() {
        commands.entity(entity).despawn();
    }
}
