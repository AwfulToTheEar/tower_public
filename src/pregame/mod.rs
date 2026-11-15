use crate::game::DespawnAfter;
use crate::game::damage::{Damage, HurtBoxOf};
use crate::game::effects::Effects;
use crate::game::melee::{Melee, MeleeOf, Melees};
use crate::game::projectile::{HitSound, Projectile, ProjectileSpeed};
use crate::game::spawn::{SpawnAfter, SpawnOriginOf, SpawnRate, Spawner};
use crate::game::weapon::{Weapon, WeaponOf};
use crate::menus::Menu;
use crate::screens::Screen;
use avian3d::prelude::{Collider, CollidingEntities, RigidBody};
use bevy::ecs::template;
use bevy::prelude::*;
use bevy_hanabi::{EffectMesh, ParticleEffect};
use std::time::Duration;

pub fn plugin(app: &mut App) {
    app.add_sub_state::<Pregame>()
        .add_systems(
            OnEnter(Pregame::CharacterSelect),
            open_character_select_menu,
        )
        .add_systems(
            OnExit(Pregame::CharacterSelect),
            close_character_select_menu,
        );
}

#[derive(SubStates, Eq, PartialEq, Clone, Hash, Debug, Default)]
#[source(Screen = Screen::Pregame)]
pub enum Pregame {
    #[default]
    CharacterSelect,
    MapSelect,
}

fn open_character_select_menu(mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::CharacterSelect);
}

fn close_character_select_menu(mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::None);
}

pub fn hacker() -> Box<dyn Scene> {
    Box::new(bsn! {
        #Hacker
    })
}

pub fn ronin() -> Box<dyn Scene> {
    let slash: fn(Entity, &mut World) -> Box<dyn Scene> = |_weapon, _world| {
        Box::new(bsn! {
            #Melee
            InheritedVisibility
            DespawnAfter(Timer::from_seconds(0.3, TimerMode::Once))
            Damage {
                sections: 3,
                penetration: 300
            }
            HitSound("audio/sound_effects/projectile_hit.wav")
            Children [
                HurtBoxOf(#Melee)
                Mesh3d(asset_value(Plane3d::new(Vec3::Y, Vec2::new(1.5, 2.) / 2.)))
                MeshMaterial3d<StandardMaterial>(asset_value(StandardMaterial {base_color: Color::WHITE, ..default()}))
                CollidingEntities
                Collider::cuboid(1.5, 1., 2.)
                Transform
            ]
        })
    };

    Box::new(bsn! {
        #Ronin
        Melees [
            #Melee
            ChildOf(#Ronin)
            @Melee {
                @spawn: slash
            }
            SpawnRate {
                rate: Duration::from_millis(1000)
            }
            Children [
                SpawnOriginOf(#Melee)
                Transform {
                    translation: Vec3 {
                        z: -1.
                    }
                }
            ]
        ]
    })
}

pub fn heavy() -> Box<dyn Scene> {
    Box::new(bsn! {
        #Heavy
    })
}

pub fn weapon_fast(owner: Entity) -> Box<dyn Scene> {
    let projectile: fn(Entity, &mut World) -> Box<dyn Scene> = |_weapon, _world| {
        Box::new(bsn! {
            @Projectile {
                @damage: {Some(Damage {
                    sections: 1,
                    penetration: 20
                })},
                @hit_sound_path: "audio/sound_effects/rifle_hit.wav"
            }
            DespawnAfter(Timer::from_seconds(2., TimerMode::Once))
        })
    };

    Box::new(bsn! {
        #Weapon
        WeaponOf(owner)
        WorldAssetRoot("weapon.gltf#Scene0")
        @Weapon {
            @spawn: projectile,
            @fire_sound_path: "audio/sound_effects/rifle.wav"
        }
        ProjectileSpeed(40.)
        SpawnRate {
            rate: Duration::from_millis(100)
        }
        Children [
            SpawnOriginOf(#Weapon)
            Transform {
                translation: Vec3 {
                    z: -0.3
                }
            }
        ]
    })
}

pub fn weapon_medium(owner: Entity) -> Box<dyn Scene> {
    let projectile: fn(Entity, &mut World) -> Box<dyn Scene> = |_weapon, _world| {
        Box::new(bsn! {
            @Projectile
            DespawnAfter(Timer::from_seconds(2., TimerMode::Once))
        })
    };

    Box::new(bsn! {
        #Weapon
        WeaponOf(owner)
        WorldAssetRoot("weapon.gltf#Scene0")
        @Weapon {
            @spawn: projectile
        }
        ProjectileSpeed(40.)
        SpawnRate {
            rate: Duration::from_millis(500)
        }
        Children [
            SpawnOriginOf(#Weapon)
            Transform {
                translation: Vec3 {
                    z: -0.3
                }
            }
        ]
    })
}

pub fn weapon_slow(owner: Entity) -> Box<dyn Scene> {
    let projectile: fn(Entity, &mut World) -> Box<dyn Scene> = |_weapon, _world| {
        Box::new(bsn! {
            @Projectile {
                @damage: {Some(Damage {
                    sections: 2,
                    penetration: 200
                })}
            }
            DespawnAfter(Timer::from_seconds(2., TimerMode::Once))
        })
    };

    Box::new(bsn! {
        #Weapon
        WeaponOf(owner)
        WorldAssetRoot("weapon.gltf#Scene0")
        @Weapon {
            @spawn: projectile,
            @fire_sound_path: "audio/sound_effects/tank_fire_heavy.wav"
        }
        ProjectileSpeed(40.)
        SpawnRate {
            rate: Duration::from_millis(2000)
        }
        Children [
            SpawnOriginOf(#Weapon)
            Transform {
                translation: Vec3 {
                    z: -0.3
                }
            }
        ]
    })
}

pub fn grenade(owner: Entity) -> Box<dyn Scene> {
    let projectile: fn(Entity, &mut World) -> Box<dyn Scene> = |_weapon, _world| {
        let explosion: fn(Entity, &mut World) -> Box<dyn Scene> = |_, world| {
            info!("spawning effect");
            let Some(effects) = world.get_resource::<Effects>() else {
                info!("Effects not found");
                return Box::new(bsn! {});
            };

            let explosion = effects.explosion.clone();

            let mut meshes = world.get_resource_mut::<Assets<Mesh>>().unwrap();

            let mesh = meshes.add(Sphere::new(1.));

            Box::new(bsn! {
                #Explosion
                template(move |_| Ok(ParticleEffect::new(explosion.clone())))
                template(move |_| Ok(EffectMesh(mesh.clone())))
                DespawnAfter(Timer::from_seconds(0.2, TimerMode::Once))
                Damage {
                    sections: 3,
                    penetration: 300
                }
                HitSound("audio/sound_effects/projectile_hit.wav")
                Children [
                    HurtBoxOf(#Explosion)
                    CollidingEntities
                    Collider::sphere(2.)
                    Transform
                ]
            })
        };

        Box::new(bsn! {
            #Projectile
            @Projectile {
                @rigid_body: RigidBody::Dynamic,
                @despawn_on_collision: false,
                @damage: {None}
            }
            @Spawner<()> {
                function: explosion
            }
            SpawnAfter<()>{
                timer: Timer::from_seconds(1., TimerMode::Once)
            }
            DespawnAfter(Timer::from_seconds(1., TimerMode::Once))
            Children [
                SpawnOriginOf(#Projectile)
                Transform
            ]
        })
    };

    Box::new(bsn! {
        #Weapon
        WeaponOf(owner)
        WorldAssetRoot("weapon.gltf#Scene0")
        @Weapon {
            @spawn: projectile,
            @fire_sound_path: "audio/sound_effects/tank_fire.wav"
        }
        ProjectileSpeed(10.)
        SpawnRate {
            rate: Duration::from_millis(2000)
        }
        Children [
            SpawnOriginOf(#Weapon)
            Transform {
                translation: Vec3 {
                    z: -0.3
                },
                rotation: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2 / 4.)
            }
        ]
    })
}
