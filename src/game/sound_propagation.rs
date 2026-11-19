use crate::game::GameLayer;
use crate::game::map::Ground;
use crate::game::navigation::Obstacle;
use crate::screens::Screen;
use crate::theme::widget;
use avian3d::prelude::{Collider, SpatialQuery, SpatialQueryFilter};
use bevy::color::palettes;
use bevy::ecs::query::QueryEntityError;
use bevy::ecs::system::{SystemId, SystemState};
use bevy::prelude::ops::log10;
use bevy::prelude::*;
use bevy_sonus::AcousticMaterial;
use std::collections::HashMap;
use std::iter::Flatten;
use std::vec::IntoIter;

pub fn plugin(app: &mut App) {
    app.init_resource::<SoundPropagationInfluenceSystem>()
        .add_observer(init_sound_propagation_volume)
        .add_observer(generate_sound_points)
        .add_observer(generate_sound_point_relations)
        .add_observer(generate_sound_point_influences)
        .add_systems(
            OnEnter(Screen::Gameplay),
            sound_propagation_test_menu.spawn(),
        )
        .add_systems(Update, debug_sound_points);
}

#[derive(Resource)]
struct SoundPropagationInfluenceSystem(
    pub  SystemId<(
        In<Entity>,
        In<Entity>,
        In<Option<(Entity, SoundPointRelation)>>,
    )>,
);

impl FromWorld for SoundPropagationInfluenceSystem {
    fn from_world(world: &mut World) -> Self {
        Self(world.register_system(generate_sound_point_influences_from_point))
    }
}

#[derive(Component, Clone, Reflect, Debug)]
#[reflect(Component)]
pub struct SoundPropagationVolume {
    pub aabb: Aabb3d,
    pub point_spacing: f32,
    pub max_volume: f32,
}

#[derive(EntityEvent)]
pub struct GenerateSoundPoints(pub Entity);

#[derive(EntityEvent)]
pub struct GenerateSoundPointRelations(pub Entity);

#[derive(EntityEvent)]
pub struct GenerateSoundPointInfluences(pub Entity);

#[derive(Component, FromTemplate, Reflect, Debug, Deref, DerefMut)]
#[reflect(Component)]
#[relationship(relationship_target = SoundPoints)]
pub struct SoundPointOf(pub Entity);

#[derive(Component, FromTemplate, Reflect, Debug)]
#[reflect(Component)]
#[relationship_target(relationship = SoundPointOf, linked_spawn)]
pub struct SoundPoints(Vec<Entity>);

#[derive(Component, Default, Clone, Reflect, Debug)]
#[reflect(Component, Default)]
pub struct SoundPoint(pub Vec3);

#[derive(Component, Clone, Default, Reflect, Debug)]
#[reflect(Component, Default)]
pub struct SoundPointNeighbors {
    pub left: Option<Entity>,
    pub right: Option<Entity>,
    pub front: Option<Entity>,
    pub back: Option<Entity>,
    pub top: Option<Entity>,
    pub bottom: Option<Entity>,
}

impl IntoIterator for SoundPointNeighbors {
    type Item = Entity;
    type IntoIter = Flatten<IntoIter<Option<Entity>>>;

    fn into_iter(self) -> Self::IntoIter {
        vec![
            self.left,
            self.right,
            self.front,
            self.back,
            self.top,
            self.bottom,
        ]
        .into_iter()
        .flatten()
    }
}

#[derive(Component, FromTemplate, Reflect, Debug)]
#[reflect(Component)]
#[relationship(relationship_target = SoundPointRelationsTo)]
pub struct SoundPointRelationTo(pub Entity);

#[derive(Component, FromTemplate, Reflect, Debug)]
#[reflect(Component)]
#[relationship_target(relationship = SoundPointRelationTo, linked_spawn)]
pub struct SoundPointRelationsTo(Vec<Entity>);

#[derive(Component, FromTemplate, Reflect, Debug)]
#[reflect(Component)]
#[relationship(relationship_target = SoundPointRelationsFrom)]
pub struct SoundPointRelationFrom(pub Entity);

#[derive(Component, FromTemplate, Reflect, Debug)]
#[reflect(Component)]
#[relationship_target(relationship = SoundPointRelationFrom, linked_spawn)]
pub struct SoundPointRelationsFrom(Vec<Entity>);
#[derive(Component, Default, Clone, Reflect, Debug)]
#[reflect(Component, Default)]
pub struct SoundPointRelation {
    between: Vec3,
}

#[derive(Component, FromTemplate, Reflect, Debug)]
#[reflect(Component)]
#[relationship(relationship_target = SoundPointInfluences)]
pub struct SoundPointInfluenceOf(pub Entity);

#[derive(Component, FromTemplate, Reflect, Debug)]
#[reflect(Component)]
#[relationship_target(relationship = SoundPointInfluenceOf, linked_spawn)]
pub struct SoundPointInfluences(Vec<Entity>);

#[derive(Component, Clone, Default, Reflect, Debug)]
pub struct SoundPointInfluence {
    direction: Vec3,
    volume: f32,
}

#[derive(Component, Default, Clone, Reflect, Debug)]
#[reflect(Default)]
pub struct SoundPointFilter {
    low_transmission: f32,
    mid_transmission: f32,
    high_transmission: f32,
}

fn sound_propagation_test_menu() -> impl Scene {
    bsn! {
        @widget::ui_root("Main Menu")
        Node {
            flex_direction: FlexDirection::Row,
            justify_items: JustifyItems::End,
            column_gap: px(20),
        }
        DespawnOnExit<Screen>(Screen::Gameplay)
        Children [
            @widget::button("Generate Sound Points")
            on(|_: On<PointerClick>, mut commands: Commands, q_sound_propagation_volumes: Query<Entity, With<SoundPropagationVolume>>| {
                for sound_propagation_volume in q_sound_propagation_volumes.iter() {
                    commands.trigger(GenerateSoundPoints(sound_propagation_volume));
                }
            })
            --
            @widget::button("Generate Sound Point Relations")
            on(|_: On<PointerClick>, mut commands: Commands, q_sound_propagation_volumes: Query<Entity, With<SoundPropagationVolume>>| {
                for sound_propagation_volume in q_sound_propagation_volumes.iter() {
                    commands.trigger(GenerateSoundPointRelations(sound_propagation_volume));
                }
            })
            --
            @widget::button("Generate Sound Point Influences")
            on(|_: On<PointerClick>, mut commands: Commands, q_sound_propagation_volumes: Query<Entity, With<SoundPropagationVolume>>| {
                for sound_propagation_volume in q_sound_propagation_volumes.iter() {
                    commands.trigger(GenerateSoundPointInfluences(sound_propagation_volume));
                }
            })
        ]
    }
}

fn init_sound_propagation_volume(ground: On<Add<Ground>>, mut commands: Commands) {
    commands
        .entity(ground.entity)
        .insert(SoundPropagationVolume {
            max_volume: 10.,
            point_spacing: 5.,
            aabb: Aabb3d::from_min_max(Vec3::ZERO, Vec3::new(10., 10., 10.)),
        });
}

fn generate_sound_points(
    generate_sound_points: On<GenerateSoundPoints>,
    mut commands: Commands,
    q_sound_propagation_volumes: Query<&SoundPropagationVolume>,
) {
    let sound_propagation_volume = generate_sound_points.0;
    let Ok(sound_propagation_volume) = q_sound_propagation_volumes.get(sound_propagation_volume)
    else {
        return;
    };

    let size = sound_propagation_volume.aabb.half_size() * 2.;

    let point_amount = UVec3::new(
        (size.x / sound_propagation_volume.point_spacing).floor() as u32,
        (size.y / sound_propagation_volume.point_spacing).floor() as u32,
        (size.z / sound_propagation_volume.point_spacing).floor() as u32,
    );

    commands
        .entity(generate_sound_points.0)
        .despawn_related::<SoundPoints>();

    let mut position_entity_map = HashMap::new();

    for i in 0..=point_amount.x {
        let x = size.x * (i as f32 / point_amount.x as f32);
        for j in 0..=point_amount.y {
            let y = size.y * (j as f32 / point_amount.y as f32);
            for k in 0..=point_amount.z {
                let z = size.z * (k as f32 / point_amount.z as f32);

                let entity = commands
                    .spawn_scene(bsn! {
                        SoundPointOf({generate_sound_points.0})
                        SoundPoint(Vec3::new(x, y, z))
                    })
                    .id();

                position_entity_map.insert(UVec3::new(i, j, k), entity);
            }
        }
    }

    for (position, entity) in position_entity_map.iter() {
        let mut neighbors = SoundPointNeighbors::default();

        if position.x > 0 {
            neighbors.left = Some(
                position_entity_map
                    .get(&(position - UVec3::X))
                    .unwrap()
                    .clone(),
            );
        }
        if position.y > 0 {
            neighbors.bottom = Some(
                position_entity_map
                    .get(&(position - UVec3::Y))
                    .unwrap()
                    .clone(),
            );
        }
        if position.z > 0 {
            neighbors.back = Some(
                position_entity_map
                    .get(&(position - UVec3::Z))
                    .unwrap()
                    .clone(),
            );
        }

        if position.x < point_amount.x {
            neighbors.right = Some(
                position_entity_map
                    .get(&(position + UVec3::X))
                    .unwrap()
                    .clone(),
            );
        }
        if position.y < point_amount.y {
            neighbors.top = Some(
                position_entity_map
                    .get(&(position + UVec3::Y))
                    .unwrap()
                    .clone(),
            );
        }
        if position.z < point_amount.z {
            neighbors.front = Some(
                position_entity_map
                    .get(&(position + UVec3::Z))
                    .unwrap()
                    .clone(),
            );
        }

        commands.entity(*entity).insert(neighbors);
    }
}

fn generate_sound_point_relations(
    generate_sound_point_relations: On<GenerateSoundPointRelations>,
    mut commands: Commands,
    q_sound_propagation_volumes: Query<
        (&GlobalTransform, &SoundPoints),
        With<SoundPropagationVolume>,
    >,
    q_sound_points: Query<(Entity, &SoundPoint)>,
    q_obstacles: Query<&AcousticMaterial, (With<Obstacle>, With<Collider>)>,
    spatial_query: SpatialQuery,
) {
    let Ok((offset, sound_points)) =
        q_sound_propagation_volumes.get(generate_sound_point_relations.0)
    else {
        return;
    };

    for [(entity_a, point_a), (entity_b, point_b)] in q_sound_points
        .iter_combinations()
        .filter(|[(entity, _), _]| sound_points.0.contains(entity))
    {
        let between = point_b.0 - point_a.0;
        let res = spatial_query.cast_ray(
            offset.translation() + point_a.0,
            Dir3::new(between).unwrap(),
            between.length(),
            false,
            &SpatialQueryFilter::from_mask(GameLayer::Obstacles),
        );

        let collision = res.and_then(|data| {
            let material = q_obstacles.get(data.entity).ok()?;

            Some(bsn! {
                SoundPointFilter {
                    low_transmission: {material.low_transmission},
                    mid_transmission: {material.mid_transmission},
                    high_transmission: {material.high_transmission},
                }
            })
        });

        commands.spawn_scene(bsn! {
            SoundPointRelationFrom(entity_a)
            SoundPointRelationTo(entity_b)
            @collision
            SoundPointRelation {
                between: between
            }
        });
    }
}

fn generate_sound_point_influences(
    generate_sound_point_influences: On<GenerateSoundPointInfluences>,
    mut commands: Commands,
    sound_propagation_influence_system: Res<SoundPropagationInfluenceSystem>,
    q_sound_propagation_volumes: Query<&SoundPoints>,
) -> Result {
    let sound_points = q_sound_propagation_volumes.get(generate_sound_point_influences.0)?;

    for point in sound_points.0.clone().into_iter() {
        commands.run_system_with(
            sound_propagation_influence_system.0,
            (generate_sound_point_influences.0, point, None),
        )
    }

    Ok(())
}

fn generate_sound_point_influences_from_point(
    (In(sound_propagation_volume_entity), In(point), In(origin)): (
        In<Entity>,
        In<Entity>,
        In<Option<(Entity, SoundPointRelation)>>,
    ),
    mut commands: Commands,
    sound_propagation_influence_system: Res<SoundPropagationInfluenceSystem>,
    q_sound_propagation_volumes: Query<&SoundPropagationVolume>,
    q_sound_points: Query<(&SoundPointRelationsTo, &SoundPointNeighbors), With<SoundPoint>>,
    q_sound_point_relations: Query<(
        Entity,
        &SoundPointRelation,
        &SoundPointRelationTo,
        &SoundPointRelationFrom,
        Option<&SoundPointFilter>,
    )>,
) {
    let Ok(sound_propagation_volume) =
        q_sound_propagation_volumes.get(sound_propagation_volume_entity)
    else {
        return;
    };

    let Ok(reference_relations) = q_sound_points.get(point).map(|(reference_relations, _)| {
        reference_relations.iter().flat_map(|relation_entity| {
            let (_, _, _, from, _) = q_sound_point_relations.get(relation_entity)?;

            Ok::<(Entity, Entity), QueryEntityError>((relation_entity, from.0))
        })
    }) else {
        return;
    };

    let relations;

    let mut extra_distance = None;

    if let Some((entity, relation)) = origin.clone() {
        extra_distance = Some(relation.between.length());
        relations = reference_relations
            .flat_map(|(_, target_from)| {
                q_sound_point_relations
                    .iter()
                    .find(|(_, _, to, from, _)| to.0 == entity && from.0 == target_from)
            })
            .collect::<Vec<_>>()
    } else {
        relations = reference_relations
            .flat_map(|(relation, _)| q_sound_point_relations.get(relation))
            .collect::<Vec<_>>();
    }

    let mut unobstructed_points = relations
        .iter()
        .flat_map(|(relation_entity, relation, _, _, option_filter)| {
            if let Some(filter) = option_filter {
                return Some((*relation_entity, *relation, *filter));
            }

            None
        })
        .collect::<Vec<_>>();

    unobstructed_points.sort_by(|(_, relation_a, _), (_, relation_b, _)| {
        relation_a
            .between
            .length()
            .partial_cmp(&relation_b.between.length())
            .unwrap()
    });

    for (relation_entity, relation, filter) in unobstructed_points.iter() {
        let volume = sound_propagation_volume.max_volume
            - 20. * log10(relation.between.length() + extra_distance.unwrap_or(0.));

        if volume < 0.05 {
            break;
        }

        let filter = (*filter).clone();

        commands.spawn_scene(bsn! {
            SoundPointInfluenceOf({*relation_entity})
            filter
            SoundPointInfluence {
                direction: {relation.between.normalize()},
                volume: volume
            }
        });
    }

    let mut collision_edge_points = relations
        .iter()
        .flat_map(
            |(relation_entity, relation, _, relation_from, option_filter)| {
                if option_filter.is_some() {
                    return None;
                }

                let (_, neighbors) = q_sound_points.get(relation_from.0).ok()?;

                if !neighbors.clone().into_iter().any(|neighbor| {
                    unobstructed_points
                        .iter()
                        .any(|(entity, ..)| *entity == neighbor)
                }) {
                    return None;
                }

                Some((relation_from.0, relation_entity, relation))
            },
        )
        .collect::<Vec<_>>();

    collision_edge_points.sort_by(|(_, _, relation_a), (_, _, relation_b)| {
        relation_a
            .between
            .length()
            .partial_cmp(&relation_b.between.length())
            .unwrap()
    });

    for (other_point, relation_entity, relation) in collision_edge_points.into_iter() {
        let volume = sound_propagation_volume.max_volume
            - 20. * log10(relation.between.length() + extra_distance.unwrap_or(0.));

        if volume < 0.05 {
            break;
        }

        commands.spawn_scene(bsn! {
            SoundPointInfluenceOf({*relation_entity})
            SoundPointInfluence {
                direction: {relation.between.normalize()},
                volume: volume
            }
        });

        commands.run_system_with(
            sound_propagation_influence_system.0,
            (sound_propagation_volume_entity, other_point, origin.clone()),
        )
    }
}

fn debug_sound_points(
    q_sound_propagation_volumes: Query<(&GlobalTransform, &SoundPropagationVolume, &SoundPoints)>,
    q_sound_points: Query<(&SoundPoint, Option<&SoundPointRelationsFrom>)>,
    q_sound_point_relations: Query<(&SoundPointRelation, Option<&SoundPointInfluences>)>,
    q_sound_point_influences: Query<(&SoundPointInfluence)>,
    mut gizmos: Gizmos,
) {
    for (transform, sound_propagation_volume, sound_points) in q_sound_propagation_volumes.iter() {
        gizmos.aabb_3d(
            sound_propagation_volume.aabb,
            transform.clone(),
            palettes::tailwind::RED_500,
        );

        for (sound_point, relations) in sound_points
            .iter()
            .flat_map(|entity| q_sound_points.get(entity))
        {
            gizmos.sphere(
                transform.translation() + sound_point.0,
                0.1,
                palettes::tailwind::GREEN_500,
            );

            let Some(relations) = relations else { continue };

            for (relation, influences) in relations
                .iter()
                .flat_map(|entity| q_sound_point_relations.get(entity))
            {
                gizmos.line(
                    transform.translation() + sound_point.0,
                    transform.translation() + sound_point.0 + relation.between,
                    palettes::tailwind::BLUE_500,
                );

                let Some(influences) = influences else {
                    continue;
                };

                for influence in influences
                    .iter()
                    .flat_map(|entity| q_sound_point_influences.get(entity))
                {
                    gizmos.line(
                        transform.translation() + sound_point.0,
                        transform.translation() + sound_point.0 + influence.direction,
                        palettes::tailwind::YELLOW_500,
                    );
                }
            }
        }
    }
}
