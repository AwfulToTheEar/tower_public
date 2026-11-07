use crate::{AppSystems, PausableSystems};
use bevy::prelude::*;
use crate::unit::Died;

pub fn plugin(app: &mut App) {
    app.add_observer(on_death_mark_for_despawn);
    app.add_systems(
        Update,
        despawn_marked_entities
            .in_set(AppSystems::Update)
            .in_set(PausableSystems),
    );
}

#[derive(Component)]
pub struct ToBeDespawned;

fn on_death_mark_for_despawn(e_died: On<Died>, mut commands: Commands) {
    commands.entity(e_died.0).insert(ToBeDespawned);
}

fn despawn_marked_entities(
    mut commands: Commands,
    q_to_be_despawned: Query<Entity, With<ToBeDespawned>>,
) {
    for entity in q_to_be_despawned.iter() {
        //commands.entity(entity).despawn();
    }
}
