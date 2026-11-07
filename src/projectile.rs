use crate::damage::{Damage, HurtBoxOf};
use crate::game::{DespawnLink, DespawnOnCollision};
use avian3d::{
    collision::collider::Collider,
    dynamics::rigid_body::{LinearVelocity, RigidBody},
    math::Scalar,
};
use bevy::prelude::*;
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
pub struct HitSound(pub Handle<AudioSource>);

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
pub struct ProjectileAsset(pub Handle<Image>);

#[derive(SceneComponent, Default, Clone)]
#[scene(ProjectileProps)]
pub struct Projectile;

pub struct ProjectileProps {
    pub world_asset_path: String,
    pub hit_sound_path: String,
    pub despawn_on_collision: bool,
    pub damage: Damage,
    pub size: Vec3,
    pub velocity: Vec3,
}

impl Default for ProjectileProps {
    fn default() -> Self {
        Self {
            world_asset_path: "projectile.gltf#Scene0".to_string(),
            hit_sound_path: "audio/sound_effects/projectile_hit.wav".to_string(),
            despawn_on_collision: true,
            damage: Damage {
                sections: 1,
                penetration: 100,
            },
            size: Vec3::new(0.1, 0.2, 0.1),
            velocity: Vec3::ZERO,
        }
    }
}

impl Projectile {
    fn scene(props: ProjectileProps) -> impl Scene {
        bsn! {
            #Projectile
            template_value(props.damage)
            template_value(RigidBody::Kinematic)
            LinearVelocity({props.velocity})
            Visibility::Inherited
            HitSound({props.hit_sound_path})
            Children [
                HurtBoxOf(#Projectile)
                {props.despawn_on_collision.then_some(template_value(DespawnOnCollision))}
                DespawnLink(#Projectile)
                Collider::cuboid(Scalar::from(props.size.x), Scalar::from(props.size.y), Scalar::from(props.size.z))
                Transform,
                WorldAssetRoot({props.world_asset_path})
                Transform {
                    rotation: Quat::from_rotation_z(PI / 2.),
                }
            ]
        }
    }
}
