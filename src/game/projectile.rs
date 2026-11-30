use crate::game::damage::{Damage, HurtBoxOf};
use crate::game::{DespawnLink, DespawnOnCollision};
use avian3d::prelude::CollidingEntities;
use avian3d::{
    collision::collider::Collider,
    dynamics::rigid_body::{LinearVelocity, RigidBody},
};
use bevy::prelude::*;
use bevy_seedling::prelude::AudioSample;
use std::f32::consts::PI;

pub fn plugin(_app: &mut App) {}

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
#[relationship(relationship_target = ProjectileCollection)]
pub struct ProjectileOf(Entity);

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
#[relationship_target(relationship = ProjectileOf, linked_spawn)]
pub struct ProjectileCollection(Vec<Entity>);

#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
pub struct ProjectileSpeed(pub f32);

#[derive(Component, Reflect, FromTemplate, Clone)]
#[reflect(Component)]
pub struct FireSound(pub Handle<AudioSource>);

#[derive(Component, Reflect, FromTemplate, Clone)]
#[reflect(Component)]
pub struct HitSound(pub Handle<AudioSample>);

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
pub struct ProjectileAsset(pub Handle<Image>);

#[derive(SceneComponent, Default, Clone)]
#[scene(ProjectileProps)]
pub struct Projectile;

pub struct ProjectileProps {
    pub rigid_body: RigidBody,
    pub world_asset_path: String,
    pub hit_sound_path: String,
    pub despawn_on_collision: bool,
    pub damage: Option<Damage>,
    pub size: Vec3,
    pub velocity: Vec3,
}

impl Default for ProjectileProps {
    fn default() -> Self {
        Self {
            rigid_body: RigidBody::Kinematic,
            world_asset_path: "projectile.gltf#Scene0".to_string(),
            hit_sound_path: "audio/sound_effects/projectile_hit.wav".to_string(),
            despawn_on_collision: true,
            damage: Some(Damage {
                sections: 1,
                penetration: 100,
            }),
            size: Vec3::new(0.1, 0.2, 0.1),
            velocity: Vec3::ZERO,
        }
    }
}

impl Projectile {
    fn scene(props: ProjectileProps) -> impl Scene {
        let despawn_on_collision = props
            .despawn_on_collision
            .then_some(bsn! {DespawnOnCollision});
        let damage = props.damage.map(|component| bsn! {component});
        bsn! {
            #Projectile
            @damage
            props.rigid_body
            LinearVelocity({props.velocity})
            Visibility::Inherited
            HitSound({props.hit_sound_path})
            Children [
                HurtBoxOf(#Projectile)
                @despawn_on_collision
                DespawnLink(#Projectile)
                CollidingEntities
                Collider::cuboid(props.size.x, props.size.y, props.size.z)
                Transform
                --
                WorldAssetRoot({props.world_asset_path})
                Transform {
                    rotation: Quat::from_rotation_z(PI / 2.),
                }
            ]
        }
    }
}
