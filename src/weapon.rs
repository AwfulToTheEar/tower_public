use crate::audio::sound_effect;
use crate::map::Map;
use crate::projectile::{FireSound, ProjectileSpeed};
use crate::spawn::{
    AddSpawnerOrigin, InitialSpawnCooldownStarted, SpawnAfter, SpawnAttachedTo, SpawnOriginOf,
    SpawnOrigins, SpawnRate, SpawnScene, SpawnSceneOrigin, SpawnTriggered, SpawnUtils, SpawnedBy,
    Spawner,
};
use crate::game::DespawnAfter;
use crate::{AppSystems, PausableSystems};
use avian3d::prelude::LinearVelocity;
use bevy::ecs::template::{EntityTemplate, TemplateContext};
use bevy::prelude::*;
use std::f32::consts::PI;
use std::time::Duration;

pub fn plugin(app: &mut App) {
    app.add_observer(on_from_weapon_spawn_triggered);
    app.add_observer(on_spawn_weapon_scene);
    app.add_spawner_origin::<FromWeapon>();
}

#[derive(Component, Reflect, FromTemplate)]
#[relationship_target(relationship = WeaponOf)]
#[reflect(Component)]
pub struct Weapons(Vec<Entity>);

#[derive(Component, Reflect, FromTemplate)]
#[relationship(relationship_target = Weapons)]
#[reflect(Component)]
pub struct WeaponOf(pub Entity);

#[derive(Default, Clone)]
pub struct FromWeapon {
    pub velocity: Option<Vec3>,
}

impl SpawnSceneOrigin for FromWeapon {}

#[derive(SceneComponent, Reflect, Default, Clone)]
#[scene(WeaponProps)]
#[reflect(Component)]
pub struct Weapon;

pub struct WeaponProps {
    pub fire_sound_path: String,
    pub spawn_attached_to: SpawnAttachedTo,
    pub spawn: fn(Entity, &mut World) -> Box<dyn Scene>,
}

impl Default for WeaponProps {
    fn default() -> Self {
        Self {
            fire_sound_path: "audio/sound_effects/tank_fire.wav".to_string(),
            spawn_attached_to: SpawnAttachedTo::Map,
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

impl Weapon {
    fn scene(props: WeaponProps) -> impl Scene {
        bsn! {
            #Weapon
            @Spawner::<FromWeapon> {
                function: {props.spawn},
                @attached_to: {props.spawn_attached_to}
            }
            FireSound({props.fire_sound_path})
            Visibility::Inherited
            Transform
        }
    }
}

fn on_from_weapon_spawn_triggered(
    event: On<SpawnTriggered<FromWeapon>>,
    mut q_weapons: Query<
        (
            &WeaponOf,
            Option<&SpawnOrigins>,
            Option<&mut SpawnRate>,
            &SpawnAttachedTo,
            Has<InitialSpawnCooldownStarted>,
            Option<&ProjectileSpeed>,
            Option<&FireSound>,
        ),
        With<Weapon>,
    >,
    q_spawn_origins: Query<(&Transform, &GlobalTransform), With<SpawnOriginOf>>,
    transform_helper: TransformHelper,
    mut commands: Commands,
) {
    let Ok((
        weapon_of,
        option_spawn_origins,
        option_spawn_rate,
        spawn_attached_to,
        has_initial_spawn_cooldown_started,
        option_projectile_speed,
        option_fire_sound,
    )) = q_weapons.get_mut(event.entity)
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
        commands.trigger(SpawnScene::<FromWeapon> {
            entity: event.entity,
            attached_to: spawn_attached_to.clone(),
            transform: SpawnUtils::get_transform(spawn_attached_to, origin),
            data: FromWeapon {
                velocity: option_projectile_speed
                    .map(|x| SpawnUtils::get_velocity(spawn_attached_to, x.0, origin)),
            },
        });
    }

    if let Some(fire_sound) = option_fire_sound {
        info!("fire sound being played");
        commands.spawn_scene(sound_effect(fire_sound.0.clone()));
    }
}

fn on_spawn_weapon_scene(
    event: On<SpawnScene<FromWeapon>>,
    mut commands: Commands,
    spawners: Query<&Spawner<FromWeapon>>,
    map: Single<Entity, With<Map>>,
) {
    let Ok(spawner) = spawners.get(event.entity) else {
        return;
    };

    let linear_velocity = event
        .data
        .velocity
        .map(|velocity| template_value(LinearVelocity(velocity)));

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
                {linear_velocity}
            })
            .expect("could not spawn scene");
    });
}
