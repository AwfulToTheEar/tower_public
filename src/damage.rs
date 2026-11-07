use crate::audio::sound_effect;
use crate::projectile::HitSound;
use crate::spawn::SpawnedBy;
use crate::unit::{Armor, Died, Health};
use crate::{AppSystems, PausableSystems};
use avian3d::prelude::CollidingEntities;
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        check_hit.in_set(AppSystems::Update).in_set(PausableSystems),
    );
}

#[derive(Component, Default, Clone, Debug)]
pub struct Damage {
    pub sections: u8,
    pub penetration: u32,
}

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
#[relationship_target(relationship = HurtBoxOf)]
pub struct HurtBoxes(Vec<Entity>);

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
#[relationship(relationship_target = HurtBoxes)]
pub struct HurtBoxOf(pub Entity);

pub fn check_hit(
    mut commands: Commands,
    mut q_hit_boxes: Query<
        (Entity, &CollidingEntities, &mut Health, Option<&mut Armor>),
        Changed<CollidingEntities>,
    >,
    q_source: Query<(&Damage, Option<&SpawnedBy>, Option<&HitSound>)>,
    q_hurt_boxes: Query<&HurtBoxOf>,
) {
    for (entity, colliding_entities, mut health, mut option_armor) in q_hit_boxes.iter_mut() {
        for colliding_entity in colliding_entities.0.iter() {
            let Ok(hurt_box_of) = q_hurt_boxes.get(*colliding_entity) else {
                continue;
            };

            let Ok((damage, option_shooter, option_hit_sound)) = q_source.get(hurt_box_of.0) else {
                continue;
            };

            if let Some(shooter) = option_shooter
                && shooter.0 == entity
            {
                continue;
            }

            if let Some(HitSound(h)) = option_hit_sound {
                commands.spawn_scene(sound_effect(h.clone()));
            }

            let mut penetration = damage.penetration as i32;
            let mut sections = damage.sections;

            info!(
                "{} hit {}, dealing {:?} damage",
                entity, colliding_entity, damage
            );

            if let Some(armor) = option_armor.as_mut() {
                while let Some(section) = armor.iter_mut().last() {
                    penetration -= *section as i32;

                    info!("penetration: {}, section: {}", penetration, *section);

                    if penetration < 0 {
                        *section = -penetration as u32;
                        break;
                    }

                    armor.pop();
                    sections -= 1;

                    if sections == 0 {
                        break;
                    }
                }

                info!("target has {:?} armor", armor);
            }

            if sections == 0 || penetration < 0 {
                continue;
            }

            if sections >= health.current {
                health.current = 0;
                commands.trigger(Died(entity));

                info!("target has {:?} health", health);
                continue;
            }

            health.current -= sections;

            info!("target has {:?} health", health);
        }
    }
}
