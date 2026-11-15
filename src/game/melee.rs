use crate::audio::sound_effect;
use crate::game::map::Map;
use crate::game::projectile::FireSound;
use crate::game::spawn::{
    AddSpawnerOrigin, InitialSpawnCooldownStarted, SpawnAttachedTo, SpawnOriginOf, SpawnOrigins,
    SpawnRate, SpawnScene, SpawnSceneOrigin, SpawnTriggered, SpawnUtils, SpawnedBy, Spawner,
};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_observer(on_from_melee_spawn_triggered)
        .add_observer(on_spawn_melee_scene)
        .add_spawner_origin::<FromMelee>();
}

#[derive(Component, Reflect, FromTemplate)]
#[relationship_target(relationship = MeleeOf)]
#[reflect(Component)]
pub struct Melees(Vec<Entity>);

#[derive(Component, Reflect, FromTemplate)]
#[relationship(relationship_target = Melees)]
#[reflect(Component)]
pub struct MeleeOf(pub Entity);

#[derive(Default, Clone)]
pub struct FromMelee;

impl SpawnSceneOrigin for FromMelee {}

#[derive(SceneComponent, Reflect, Default, Clone)]
#[scene(MeleeProps)]
#[reflect(Component)]
pub struct Melee;

pub struct MeleeProps {
    pub fire_sound_path: String,
    pub spawn: fn(Entity, &mut World) -> Box<dyn Scene>,
}

impl Default for MeleeProps {
    fn default() -> Self {
        Self {
            fire_sound_path: "audio/sound_effects/tank_fire.wav".to_string(),
            spawn: |_, _| {
                Box::new(bsn! {
                    Name("Spawned Thing")
                    Visibility::Inherited
                    Transform
                })
            },
        }
    }
}

impl Melee {
    fn scene(props: MeleeProps) -> impl Scene {
        bsn! {
            #Weapon
            @Spawner::<FromMelee> {
                function: {props.spawn},
                @attached_to: {SpawnAttachedTo::Source}
            }
            FireSound({props.fire_sound_path})
            Visibility::Inherited
            Transform
        }
    }
}

fn on_from_melee_spawn_triggered(
    event: On<SpawnTriggered<FromMelee>>,
    mut q_melees: Query<
        (
            Option<&SpawnOrigins>,
            Option<&mut SpawnRate>,
            &SpawnAttachedTo,
            Has<InitialSpawnCooldownStarted>,
            Option<&FireSound>,
        ),
        With<Melee>,
    >,
    q_spawn_origins: Query<(&Transform, &GlobalTransform), With<SpawnOriginOf>>,
    transform_helper: TransformHelper,
    mut commands: Commands,
) {
    let Ok((
        option_spawn_origins,
        option_spawn_rate,
        spawn_attached_to,
        has_initial_spawn_cooldown_started,
        option_fire_sound,
    )) = q_melees.get_mut(event.entity)
    else {
        return;
    };

    if let Some(mut spawn_rate) = option_spawn_rate {
        if let Some(cooldown) = spawn_rate.cooldown.as_mut() {
            if !cooldown.is_finished() {
                return;
            }

            spawn_rate.cooldown = None;
            return;
        } else if let Some(initial_cooldown) = spawn_rate.initial_cooldown
            && !has_initial_spawn_cooldown_started
        {
            spawn_rate.cooldown = Some(Timer::new(initial_cooldown, TimerMode::Once));
            commands
                .entity(event.entity)
                .insert(InitialSpawnCooldownStarted);
            return;
        } else {
            spawn_rate.cooldown = Some(Timer::new(spawn_rate.rate, TimerMode::Once));
        }
    }

    let origins: Vec<(Transform, GlobalTransform)> = SpawnUtils::get_origins(
        event.entity,
        option_spawn_origins,
        q_spawn_origins,
        transform_helper,
    );

    for origin in origins {
        commands.trigger(SpawnScene {
            entity: event.entity,
            attached_to: spawn_attached_to.clone(),
            transform: SpawnUtils::get_transform(spawn_attached_to, origin),
            data: FromMelee,
        });
    }

    if let Some(fire_sound) = option_fire_sound {
        commands.spawn_scene(sound_effect(fire_sound.0.clone()));
    }
}

fn on_spawn_melee_scene(
    event: On<SpawnScene<FromMelee>>,
    mut commands: Commands,
    spawners: Query<&Spawner<FromMelee>>,
    map: Single<Entity, With<Map>>,
) {
    let Ok(spawner) = spawners.get(event.entity) else {
        return;
    };

    let entity = match event.attached_to {
        SpawnAttachedTo::Map => map.entity(),
        SpawnAttachedTo::Source => event.entity,
    };

    let function = spawner.function;
    let event = event.clone();

    commands.queue(move |world: &mut World| {
        let scene = (function)(event.entity, world);
        world
            .spawn_scene(bsn! {
                SpawnedBy({event.entity})
                ChildOf(entity)
                event.transform
                @{scene}
            })
            .expect("could not spawn scene");
    });
}
