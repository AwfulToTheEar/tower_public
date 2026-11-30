use crate::PausableSystems;
use crate::game::ai::AiSystems;
use crate::game::ai::alert::{Alert, AlertInfo, AlertOrigin};
use crate::game::navigation::{MoveTowards, ObstacleBoundPoint, Occluded, Path};
//use crate::game::octree::Tree;
use crate::game::player::Player;
use crate::game::unit::{VisionOf, Visions};
use crate::game::{GameLayer, GameplaySystems};
use crate::screens::Screen;
use avian3d::prelude::{
    Collider, CollidingEntities, CollisionLayers, LockedAxes, RigidBody, Sensor,
};
use bevy::prelude::*;
use moonshine_kind::{Instance, Kind};
use std::collections::HashSet;
use crate::game::ai::player::{LastKnownPlayerPosition, TimeSinceLastAcquiredPlayerPosition, TimeWhenLastAcquiredPlayerPosition};

pub fn plugin(app: &mut App) {
    app.add_observer(enemy_add_vision)
        .add_observer(enemy_add_bound_point_sensor)
        .add_systems(Update, (enemy_alert_when_player_enter_vision, enemy_update_perceived_player_position_when_in_view).chain().in_set(GameplaySystems).in_set(PausableSystems).before(AiSystems))
    /*.add_systems(
        Update,
        enemy_move_towards_closest_occluded_obstacle_bound_point
            .in_set(GameplaySystems)
            .in_set(PausableSystems),
    )*/;
}

#[derive(Component, Default, Clone, Reflect)]
#[reflect(Component)]
#[type_path = "api"]
#[require(LockedAxes::ROTATION_LOCKED, DespawnOnExit::<Screen>(Screen::Gameplay))]
pub struct Enemy;

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
pub struct ObstacleBoundPointSensorRef(Entity);

impl ObstacleBoundPointSensorRef {
    pub fn entity(&self) -> Entity {
        self.0
    }
}

impl RelationshipTarget for ObstacleBoundPointSensorRef {
    const LINKED_SPAWN: bool = true;
    type Relationship = ObstacleBoundPointSensorOf;
    type Collection = Entity;

    fn collection(&self) -> &Self::Collection {
        &self.0
    }

    fn collection_mut_risky(&mut self) -> &mut Self::Collection {
        &mut self.0
    }

    fn from_collection_risky(collection: Self::Collection) -> Self {
        Self(collection)
    }
}

#[derive(SceneComponent, Reflect, FromTemplate)]
#[relationship(relationship_target = ObstacleBoundPointSensorRef)]
#[reflect(Component)]
pub struct ObstacleBoundPointSensorOf(pub Entity);

impl ObstacleBoundPointSensorOf {
    fn scene() -> impl Scene {
        bsn! {@ObstacleBoundPointSensor}
    }
}

#[derive(SceneComponent, Reflect, Clone, Default)]
#[reflect(Component)]
pub struct ObstacleBoundPointSensor;

impl ObstacleBoundPointSensor {
    fn scene() -> impl Scene {
        bsn! {
            Transform
            Collider::sphere(100.)
            Sensor
            CollisionLayers::new(GameLayer::Default, GameLayer::ObstacleBoundPoints)
            CollidingEntities
        }
    }
}

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
#[require(DespawnOnExit::<Screen>(Screen::Gameplay))]
pub struct PerceivedPlayer(Entity);

impl PerceivedPlayer {
    pub fn entity(&self) -> Entity {
        self.0
    }
}

impl RelationshipTarget for PerceivedPlayer {
    const LINKED_SPAWN: bool = true;
    type Relationship = PerceivedPlayerOf;
    type Collection = Entity;

    fn collection(&self) -> &Self::Collection {
        &self.0
    }

    fn collection_mut_risky(&mut self) -> &mut Self::Collection {
        &mut self.0
    }

    fn from_collection_risky(collection: Self::Collection) -> Self {
        Self(collection)
    }
}

#[derive(Component, Reflect, FromTemplate)]
#[relationship(relationship_target = PerceivedPlayer)]
#[reflect(Component)]
pub struct PerceivedPlayerOf(pub Entity);

pub struct PerceivedPlayerSenor;

impl Kind for PerceivedPlayerSenor {
    type Filter = (With<ObstacleBoundPointSensor>, With<PerceivedPlayerOf>);
}

fn enemy_add_vision(enemy: On<Add<Enemy>>, mut commands: Commands) {
    let vision_length = 3.;
    let vision_radius = 2.;

    commands.spawn_scene(bsn! {
        ChildOf({enemy.entity})
        Transform
        Children [
            VisionOf({enemy.entity})
            Collider::cone(vision_radius, vision_length)
            CollidingEntities
            Sensor
            CollisionLayers::new([GameLayer::Default], [GameLayer::Obstacles, GameLayer::Player])
            Transform::from_translation(-Vec3::Z * vision_length / 2.).looking_to(Dir3::Y, Dir3::Z)
        ]
    });
}

fn enemy_add_bound_point_sensor(
    enemy: On<Add<Enemy>>, mut commands: Commands
) {
    commands.spawn_scene(bsn! {
        ChildOf({enemy.entity})
        @ObstacleBoundPointSensorOf({enemy.entity})
    });
}

fn enemy_alert_when_player_enter_vision(
    mut commands: Commands,
    s_player: Single<(Instance<Player>, &GlobalTransform)>,
    q_enemies: Query<(Instance<Enemy>, &Visions)>,
    q_visions: Query<&CollidingEntities, (With<VisionOf>, Changed<CollidingEntities>)>,
) {
    for enemy in q_enemies.iter().flat_map(|(enemy, visions)| {
        let colliding_entities = visions
            .iter()
            .flat_map(|vision| {
                q_visions
                    .get(vision)
                    .map(|colliding_entities| colliding_entities.iter().cloned())
            })
            .flatten()
            .collect::<Vec<_>>();

        colliding_entities
            .contains(&s_player.0.entity())
            .then(|| enemy)
    }) {
        commands.trigger(Alert {
            entity: enemy.entity(),
            origin: AlertOrigin::Vision,
            info: AlertInfo::Position(s_player.1.translation()),
            confidence: 1.0,
        })
    }
}

fn enemy_update_perceived_player_position_when_in_view(
    time: Res<Time>,
    s_player: Single<(Instance<Player>, &GlobalTransform)>,
    mut q_enemies: Query<(&mut LastKnownPlayerPosition, &mut TimeWhenLastAcquiredPlayerPosition, &Visions), With<Enemy>>,
    q_visions: Query<&CollidingEntities, With<VisionOf>>,
) {
    for (mut last_known_player_position, mut time_when) in
        q_enemies
            .iter_mut()
            .flat_map(|(last_known_player_position, time_when, visions)| {
                let colliding_entities = visions
                    .iter()
                    .flat_map(|vision| {
                        q_visions
                            .get(vision)
                            .map(|colliding_entities| colliding_entities.iter().cloned())
                    })
                    .flatten()
                    .collect::<Vec<_>>();

                colliding_entities
                    .contains(&s_player.0.entity())
                    .then(|| (last_known_player_position, time_when))
            })
    {
        last_known_player_position.0 = s_player.1.translation();
        time_when.0 = time.elapsed();
    }
}

fn enemy_move_towards_player(
    enemy: On<Add<Enemy>>,
    mut commands: Commands,
    s_player: Single<Entity, With<Player>>,
) {
    commands
        .entity(enemy.entity)
        .insert(MoveTowards::Entity(s_player.entity()));
}

/*fn enemy_move_towards_closest_occluded_obstacle_bound_point(
    mut commands: Commands,
    s_tree: Single<(&GlobalTransform, &Tree)>,
    _: Single<(), (Changed<Transform>, With<Player>)>,
    mut q_enemys: Query<(Entity, &GlobalTransform, Option<&mut MoveTowards>), With<Enemy>>,
    q_obstacle_bound_points: Query<
        (Entity, &GlobalTransform),
        (With<ObstacleBoundPoint>, With<Occluded>),
    >,
) {
    let (tree_transform, tree) = s_tree.into_inner();

    for (entity, transform, option_move_towards) in q_enemys.iter_mut() {
        let sphere = BoundingSphere::new(
            (transform.translation() - tree_transform.translation()) * tree.detail() as f32,
            20. * tree.detail() as f32,
        );

        let elements = tree
            .data()
            .intersect(&sphere)
            .into_iter()
            .flat_map(|id| Some(tree.data().get_element(id)?.entity))
            .collect::<HashSet<_>>();

        let mut bound_points_by_distance = q_obstacle_bound_points
            .iter()
            .flat_map(|(entity, other_transform)| {
                if !elements.contains(&entity) {
                    return None;
                }

                if other_transform.translation().is_nan() {
                    return None;
                }

                Some((
                    entity,
                    transform
                        .translation()
                        .distance(other_transform.translation()),
                ))
            })
            .collect::<Vec<_>>();

        bound_points_by_distance
            .sort_by(|(_, distance), (_, other_distance)| distance.total_cmp(other_distance));

        let Some((point_entity, _)) = bound_points_by_distance.first() else {
            continue;
        };

        let Some(move_towards) = option_move_towards else {
            commands
                .entity(entity)
                .insert(MoveTowards::Entity(*point_entity))
                .remove::<Path>();
            continue;
        };

        let MoveTowards::Entity(move_towards) = move_towards.into_inner() else {
            continue;
        };

        if move_towards == point_entity {
            continue;
        }

        *move_towards = *point_entity;
        commands.entity(entity).remove::<Path>();
    }
}*/
