use crate::audio::sound_effect;
use crate::game::projectile::HitSound;
use crate::game::spawn::SpawnedBy;
use crate::game::unit::{Armor, Died, Health};
use crate::{AppSystems, PausableSystems};
use avian3d::prelude::CollidingEntities;
use bevy::prelude::*;
use std::collections::HashSet;
use crate::game::GameplaySystems;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        check_hit.in_set(AppSystems::Update).in_set(PausableSystems).in_set(GameplaySystems),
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
    mut q_hit_boxes: Query<(Entity, &mut Health, Option<&mut Armor>)>,
    q_source: Query<(Entity, &Damage, Option<&SpawnedBy>, Option<&HitSound>)>,
    q_hurt_boxes: Query<(&CollidingEntities, &HurtBoxOf), Changed<CollidingEntities>>,
) {
    for (source, damage, option_shooter, option_hit_sound) in q_source.iter() {
        let colliding_hurt_boxes = q_hurt_boxes
            .iter()
            .flat_map(|(colliding_entities, hurt_box_of)| {
                (hurt_box_of.0 == source).then_some(colliding_entities.0.iter())
            })
            .flatten()
            .collect::<HashSet<_>>();

        for (hitbox, mut health, mut option_armor) in q_hit_boxes
            .iter_mut()
            .filter(|(entity, ..)| colliding_hurt_boxes.contains(entity))
        {
            if let Some(shooter) = option_shooter
                && shooter.0 == hitbox
            {
                continue;
            }

            if let Some(HitSound(h)) = option_hit_sound {
                commands.spawn_scene(sound_effect(h.clone()));
            }

            let mut penetration = damage.penetration as i32;
            let mut sections = damage.sections;

            if let Some(armor) = option_armor.as_mut() {
                while let Some(section) = armor.iter_mut().last() {
                    penetration -= *section as i32;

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
            }

            if sections == 0 || penetration < 0 {
                continue;
            }

            if sections >= health.current {
                health.current = 0;
                commands.trigger(Died(hitbox));
                continue;
            }

            health.current -= sections;
        }
    }
}
