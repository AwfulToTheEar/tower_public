use crate::game::audionimbus::audio::{SharedDirection, SpatialNode};
use crate::game::audionimbus::consts::{
    AMBISONICS_ORDER, IMPULSE_RESPONSE_DURATION, LISTENER_HEIGHT, ROOM_SIZE,
};
use crate::game::map::Map;
use crate::game::player::Player;
use crate::screens::Screen;
use audionimbus::bevy::{Scene as AudioScene, *};
use audionimbus::{
    DistanceAttenuationModel, PathingVisualizationCallback, Vector3, distance_attenuation,
};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::color::palettes;
use bevy::prelude::*;
use bevy_seedling::edge::Connect;
use bevy_seedling::prelude::{EffectOf, MainBus};
use bevy_seedling::sample::SamplePlayer;
use std::sync::Arc;

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(add_map_audio_scene).add_systems(
            OnEnter(Screen::Gameplay),
            (set_shared_simulation_inputs).chain(),
        );
        app.add_systems(
            PostUpdate,
            sync_audio_directions.after(TransformSystems::Propagate),
        );
    }
}

#[derive(Component, Clone, Default)]
struct Attenuation(f32);

fn set_shared_simulation_inputs(mut shared_inputs: ResMut<SimulationSharedInputs>) {
    shared_inputs
        .0
        .set_reflections_shared_inputs(ReflectionsSharedInputs {
            num_rays: 16_384,
            num_bounces: 32,
            duration: IMPULSE_RESPONSE_DURATION,
            order: AMBISONICS_ORDER,
            irradiance_min_distance: 1.0,
        });
}

fn add_map_audio_scene(map: On<Add<Map>>, mut commands: Commands, context: Res<Context>) {
    commands
        .entity(map.entity)
        .insert(AudioScene::try_new(&context).expect("failed to create top-level scene"));
}

fn sync_audio_directions(
    s_listener: Single<&GlobalTransform, With<Listener>>,
    q_effects: Query<(&EffectOf, &SpatialNode)>,
    q_emitters: Query<&GlobalTransform, With<SamplePlayer>>,
) {
    let listener_transform = s_listener.compute_transform();

    for (emitter_transform, node) in q_effects
        .iter()
        .flat_map(|(effect_of, node)| Some((q_emitters.get(effect_of.0).ok()?, node)))
    {
        let world_offset = emitter_transform.translation() - s_listener.translation();
        let local_offset = listener_transform.rotation.inverse() * world_offset;
        let direction = local_offset.normalize_or_zero();

        node.direction.store(if direction.length_squared() > 0.0 {
            direction
        } else {
            Vec3::NEG_Z
        });
    }
}
