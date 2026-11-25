use std::sync::Arc;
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
use bevy_seedling::prelude::MainBus;

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app
            .add_observer(add_player_listener)
            .add_observer(add_map_audio_scene)
            .add_systems(
                OnEnter(Screen::Gameplay),
                (set_shared_simulation_inputs, spawn_orb).chain(),
            )
            .add_systems(Update, update_attenuation);

        app.add_systems(
            PostUpdate,
            sync_audio_directions.after(TransformSystems::Propagate),
        );
    }
}

#[derive(Component, Clone, Default)]
struct Attenuation(f32);

fn set_shared_simulation_inputs(
    mut shared_inputs: ResMut<SimulationSharedInputs>,
) {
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

fn add_player_listener(
    player: On<Add<Player>>,
    mut commands: Commands,
    simulation: Res<Simulation>,
) {
    commands.entity(player.entity).insert((
        Listener,
        Attenuation(0.),
        Source::try_new(&simulation).expect("failed to create listener source"),
    ));
}

fn add_map_audio_scene(map: On<Add<Map>>, mut commands: Commands, context: Res<Context>) {
    commands
        .entity(map.entity)
        .insert(AudioScene::try_new(&context).expect("failed to create top-level scene"));
}

fn spawn_orb(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    context: Res<Context>,
    simulation: Res<Simulation>,
    direct_simulation: Res<DirectSimulation>,
    reflections_reverb_simulation: Res<ReflectionsReverbSimulation>,
) {
    let direction = SharedDirection::new(Vec3::X);

    let mut entity_commands = commands.spawn((
        Name::new("Orb"),
        Source::try_new(&simulation).expect("failed to create orb source"),
        Mesh3d(meshes.add(Sphere::new(0.1).mesh().uv(32, 18))),
        MeshMaterial3d(materials.add(StandardMaterial {
            emissive: LinearRgba::rgb(60.0, 75.0, 100.0),
            ..default()
        })),
        Transform::from_xyz(6.0, LISTENER_HEIGHT, 0.0),
        PointLight::default(),
        NoFrustumCulling,
    ));

    let entity = entity_commands.id();
    entity_commands.insert(SpatialNode::new(
        entity,
        context.clone(),
        direct_simulation.output(),
        reflections_reverb_simulation.output(),
        direction,
    ));
    entity_commands.connect(MainBus);
}

fn update_attenuation(
    context: Res<Context>,
    mut q_attenuation: Query<(&GlobalTransform, &mut Attenuation)>,
    q_sources: Query<&GlobalTransform, With<Source>>,
) {
    for (transform, mut attenuation) in q_attenuation.iter_mut() {
        for source_transform in q_sources.iter() {
            attenuation.0 = distance_attenuation(
                context.as_ref(),
                source_transform.translation().as_ref().clone().into(),
                transform.translation().as_ref().clone().into(),
                &DistanceAttenuationModel::Default,
            );

            info!("{:?}", attenuation.0);
        }
    }
}

fn sync_audio_directions(
    s_listener: Single<&GlobalTransform, With<Listener>>,
    emitters: Query<(&GlobalTransform, &SpatialNode)>,
) {
    let listener_transform = s_listener.compute_transform();

    for (emitter_transform, node) in &emitters {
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
