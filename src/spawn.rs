use crate::audio::sound_effect;
use crate::map::Map;
use crate::projectile::{FireSound, ProjectileSpeed};
use crate::weapon::FromWeapon;
use crate::{AppSystems, PausableSystems};
use avian3d::prelude::LinearVelocity;
use bevy::ecs::VariantDefaults;
use bevy::prelude::*;
use std::f32::consts::PI;
use std::marker::PhantomData;
use std::time::Duration;

pub fn plugin(app: &mut App) {
    app.add_observer(on_add_spawner_origin);
    app.add_observer(on_generic_spawn_triggered);
    app.add_observer(on_spawn_generic_scene);
    app.add_systems(
        Update,
        (
            (tick_spawn_rate, tick_spawn_after::<()>).in_set(AppSystems::TickTimers),
            trigger_spawn_after_done::<()>.in_set(AppSystems::Update),
        )
            .in_set(PausableSystems),
    );
}

pub trait AddSpawnerOrigin {
    fn add_spawner_origin<S: SpawnSceneOrigin>(&mut self) -> &mut Self;
}

impl AddSpawnerOrigin for App {
    fn add_spawner_origin<S: SpawnSceneOrigin>(&mut self) -> &mut Self {
        self.add_observer(on_generic_spawn_triggered_cast_triggered::<S>);
        self.add_systems(
            Update,
            (
                tick_spawn_after::<S>.in_set(AppSystems::TickTimers),
                trigger_spawn_after_done::<S>.in_set(AppSystems::Update),
            )
                .in_set(PausableSystems),
        );

        self
    }
}

pub trait SpawnSceneOrigin: Default + Clone + Unpin + Send + Sync + 'static {}

impl SpawnSceneOrigin for () {}

#[derive(EntityEvent, Clone)]
pub struct SpawnScene<S: SpawnSceneOrigin> {
    #[event_target]
    pub entity: Entity,
    pub attached_to: SpawnAttachedTo,
    pub transform: Transform,
    pub data: S,
}

#[derive(EntityEvent)]
pub struct SpawnTriggered<S: SpawnSceneOrigin> {
    #[event_target]
    pub entity: Entity,
    phantom: PhantomData<S>,
}

impl<S: SpawnSceneOrigin> SpawnTriggered<S> {
    pub fn new(entity: Entity) -> Self {
        Self {
            entity,
            phantom: PhantomData::<S>,
        }
    }
}

#[derive(SceneComponent, Clone)]
#[scene(SpawnerProps)]
pub struct Spawner<S: SpawnSceneOrigin> {
    pub function: fn(Entity, &mut World) -> Box<dyn Scene>,
    phantom: PhantomData<S>,
}

#[derive(Default)]
pub struct SpawnerProps {
    pub attached_to: SpawnAttachedTo,
}

impl<S: SpawnSceneOrigin> Spawner<S> {
    fn scene(props: SpawnerProps) -> impl Scene {
        bsn! {
            Name("Spawner")
            template_value(props.attached_to)
        }
    }
}

impl<S: SpawnSceneOrigin> Default for Spawner<S> {
    fn default() -> Self {
        Self {
            function: |_, _| Box::new(bsn! {}),
            phantom: PhantomData::<S>,
        }
    }
}

#[derive(Component, Reflect, FromTemplate, Deref)]
#[relationship_target(relationship = SpawnOriginOf)]
#[reflect(Component)]
pub struct SpawnOrigins(Vec<Entity>);

#[derive(Component, Reflect, FromTemplate)]
#[relationship(relationship_target = SpawnOrigins)]
#[reflect(Component)]
pub struct SpawnOriginOf(pub Entity);

#[derive(Component, Reflect, Default, VariantDefaults, Clone, Debug)]
#[reflect(Component)]
pub enum SpawnAttachedTo {
    #[default]
    Map,
    Source,
}

#[derive(Component, Reflect, Clone, Default)]
#[reflect(Component)]
pub struct AutoSpawning;

#[derive(Component, Reflect, Clone)]
#[reflect(Component)]
#[require(AutoSpawning)]
pub struct SpawnAfter<S: SpawnSceneOrigin> {
    pub timer: Timer,
    phantom: PhantomData<S>,
}

impl<S: SpawnSceneOrigin> Default for SpawnAfter<S> {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(1., TimerMode::Once),
            phantom: PhantomData::<S>,
        }
    }
}

#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
pub struct SpawnRate {
    pub initial_cooldown: Option<Duration>,
    pub rate: Duration,
    pub cooldown: Option<Timer>,
}

#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
pub struct InitialSpawnCooldownStarted;

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
#[relationship_target(relationship = SpawnedBy)]
pub struct Spawns(Vec<Entity>);

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
#[relationship(relationship_target = Spawns)]
pub struct SpawnedBy(pub Entity);

fn on_add_spawner_origin(
    event: On<Add, SpawnOriginOf>,
    mut commands: Commands,
    q_spawner_origins: Query<&SpawnOriginOf>,
) {
    let Ok(spawn_origin_of) = q_spawner_origins.get(event.entity) else {
        return;
    };
    commands
        .entity(event.entity)
        .insert(ChildOf(spawn_origin_of.0));
}

fn tick_spawn_rate(mut q_spawn_rates: Query<&mut SpawnRate>, time: Res<Time>) {
    for mut spawn_rate in q_spawn_rates.iter_mut() {
        spawn_rate.cooldown.as_mut().map(|x| x.tick(time.delta()));
    }
}

fn tick_spawn_after<S: SpawnSceneOrigin>(
    mut q_spawn_after: Query<&mut SpawnAfter<S>>,
    time: Res<Time>,
) {
    for mut spawn_after in q_spawn_after.iter_mut() {
        spawn_after.timer.tick(time.delta());
    }
}

fn trigger_spawn_after_done<S: SpawnSceneOrigin>(
    mut commands: Commands,
    q_spawner: Query<(Entity, &SpawnAfter<S>)>,
) {
    for (entity, spawn_after) in q_spawner
        .iter()
        .filter(|spawner| spawner.1.timer.just_finished())
    {
        commands.trigger(SpawnTriggered::<S>::new(entity));

        if spawn_after.timer.mode() == TimerMode::Once {
            commands.entity(entity).remove::<SpawnAfter<S>>();
        }
    }
}

fn on_generic_spawn_triggered(
    event: On<SpawnTriggered<()>>,
    mut commands: Commands,
    q_spawner: Query<
        (&SpawnAttachedTo, Option<&SpawnOrigins>),
        (With<Spawner<()>>, With<Transform>),
    >,
    q_spawn_origins: Query<(&Transform, &GlobalTransform), With<SpawnOriginOf>>,
    transform_helper: TransformHelper,
) {
    info!("Spawner triggered");
    let Ok((attached_to, option_spawn_origins)) = q_spawner.get(event.entity) else {
        return;
    };

    let origins: Vec<(Transform, GlobalTransform)> = SpawnUtils::get_origins(
        event.entity,
        option_spawn_origins,
        q_spawn_origins,
        transform_helper,
    );

    for origin in origins {
        commands.trigger(SpawnScene::<()> {
            entity: event.entity,
            attached_to: attached_to.clone(),
            transform: SpawnUtils::get_transform(attached_to, origin),
            data: (),
        });
    }
}

fn on_spawn_generic_scene(
    event: On<SpawnScene<()>>,
    mut commands: Commands,
    spawners: Query<&Spawner<()>>,
    map: Single<Entity, With<Map>>,
) {
    info!("Generic Spawner Scene spawned");
    let Ok(spawner) = spawners.get(event.entity) else {
        return;
    };

    let entity = match event.attached_to {
        SpawnAttachedTo::Map => map.entity(),
        SpawnAttachedTo::Source => event.entity,
    };

    let function = spawner.function.clone();
    let event = event.clone();

    commands.queue(move |world: &mut World| {
        let scene = (function)(event.entity, world);
        world
            .spawn_scene(bsn! {
                SpawnedBy({event.entity})
                ChildOf(entity)
                template_value(event.transform)
                {scene}
            })
            .expect("could not spawn scene");
    });
}

fn on_generic_spawn_triggered_cast_triggered<S: SpawnSceneOrigin>(
    event: On<SpawnTriggered<()>>,
    mut commands: Commands,
    q_spawner: Query<(), With<Spawner<S>>>,
) {
    info!("Spawner cast triggered");
    let Ok(()) = q_spawner.get(event.entity) else {
        return;
    };

    commands.trigger(SpawnTriggered::<S>::new(event.entity))
}

pub struct SpawnUtils;

impl SpawnUtils {
    pub fn get_origins(
        spawner_entity: Entity,
        option_spawn_origins: Option<&SpawnOrigins>,
        q_spawn_origins: Query<(&Transform, &GlobalTransform), With<SpawnOriginOf>>,
        transform_helper: TransformHelper,
    ) -> Vec<(Transform, GlobalTransform)> {
        option_spawn_origins
            .map(|spawn_origins| spawn_origins.0.clone())
            .unwrap_or(vec![spawner_entity])
            .into_iter()
            .map(|entity| {
                q_spawn_origins
                    .get(entity)
                    .map(|(transform, global_transform)| {
                        (transform.clone(), global_transform.clone())
                    })
                    .unwrap_or((
                        Transform::default(),
                        transform_helper.compute_global_transform(entity).unwrap(),
                    ))
            })
            .collect::<Vec<_>>()
    }
    pub fn get_transform(
        attached_to: &SpawnAttachedTo,
        (transform, global_transform): (Transform, GlobalTransform),
    ) -> Transform {
        match attached_to {
            SpawnAttachedTo::Map => {
                let origin = global_transform.translation();
                let rot = global_transform.rotation() * Quat::from_rotation_z(-PI / 2.);

                Transform {
                    rotation: rot,
                    translation: origin,
                    ..default()
                }
            }
            SpawnAttachedTo::Source => transform,
        }
    }

    pub fn get_velocity(
        attached_to: &SpawnAttachedTo,
        speed: f32,
        (transform, global_transform): (Transform, GlobalTransform),
    ) -> Vec3 {
        match attached_to {
            SpawnAttachedTo::Map => {
                global_transform.rotation() * Vec3::NEG_Z * speed
            }
            SpawnAttachedTo::Source => transform.rotation * Vec3::X * speed,
        }
    }
}
