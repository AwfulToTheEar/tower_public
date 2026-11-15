use crate::game::unit::Died;
use crate::{AppSystems, PausableSystems};
use bevy::prelude::*;
use crate::game::GameplaySystems;

pub fn plugin(app: &mut App) {
    app.add_observer(on_death_mark_for_despawn);
    app.add_systems(
        Update,
        despawn_marked_entities
            .in_set(AppSystems::Update)
            .in_set(GameplaySystems)
            .in_set(PausableSystems),
    );
}

#[derive(Component)]
pub struct ToBeDespawned;

#[derive(Component, Default, Clone, Reflect)]
#[reflect(Component)]
#[type_path = "api"]
pub struct Unkillable;

fn on_death_mark_for_despawn(e_died: On<Died>, mut commands: Commands) {
    commands.entity(e_died.0).insert(ToBeDespawned);
}

fn despawn_marked_entities(
    mut commands: Commands,
    q_to_be_despawned: Query<(Entity, Has<Unkillable>), With<ToBeDespawned>>,
) {
    for (entity, unkillable) in q_to_be_despawned.iter() {
        if unkillable {
            commands.entity(entity).remove::<ToBeDespawned>();
            continue;
        }

        commands.entity(entity).despawn();
    }
}
