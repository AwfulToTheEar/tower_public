use crate::PausableSystems;
use crate::game::enemy::{ObstacleBoundPointSensorOf, PerceivedPlayer, PerceivedPlayerSenor};
use crate::game::map::Ground;
//use crate::game::octree::{OctreeSystems, Tree, TreeElement};
use crate::game::player::{Cursor, Player};
use crate::game::{DespawnNextTick, GameLayer, GameplaySystems};
use crate::screens::Screen;
use avian3d::prelude::{
    AngularVelocity, Collider, CollidingEntities, CollisionLayers, LinearVelocity, RigidBody,
    Sensor, SpatialQuery, SpatialQueryFilter,
};
use bevy::camera::primitives::MeshAabb;
use bevy::color::palettes;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::tasks::futures_lite::StreamExt;
use bevy::world_serialization::WorldInstanceReady;
use bevy_enhanced_input::prelude::*;
use bevy_tweening::lens::{
    TransformRotateAdditiveYLens, TransformRotateAxisLens, TransformRotationLens,
};
use bevy_tweening::{Lens, Tween, TweenAnim, Tweenable};
use enum_iterator::Sequence;
use moonshine_kind::Instance;
use std::collections::{HashMap, HashSet};
use std::f32::consts::{FRAC_PI_2, PI};
use vleue_navigator::prelude::{ManagedNavMesh, NavMeshSettings, NavMeshUpdateMode};
use vleue_navigator::{NavMesh, Triangulation};

pub fn plugin(app: &mut App) {
    app.init_resource::<Test>().add_systems(
        Update,
        (
            (
                create_obstacle_bound_points,
                check_obstacle_bound_points_in_perceived_player_sense,
            )
                .chain(),
            calculate_path_towards,
            display_navigator_path,
            move_along_path,
        )
            .in_set(GameplaySystems)
            .in_set(PausableSystems),
    );
}

#[derive(InputAction)]
#[action_output(bool)]
struct GetPath;

#[derive(Component, FromTemplate)]
pub struct NavBevyMesh(pub Handle<Mesh>);

#[derive(Component, Reflect, Default, Clone, Debug)]
#[require(CollisionLayers::new([GameLayer::Default, GameLayer::Obstacles], GameLayer::Default))]
#[reflect(Component)]
#[type_path = "api"]
pub struct Obstacle;

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
#[relationship_target(relationship = OcclusionFrom, linked_spawn)]
pub struct OccludedFor(Vec<Entity>);

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
#[relationship(relationship_target = OccludedFor)]
pub struct OcclusionFrom(pub Entity);

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
#[relationship(relationship_target = Occluded)]
pub struct OcclusionTo(pub Entity);

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
#[relationship_target(relationship = OcclusionTo, linked_spawn)]
pub struct Occluded(Vec<Entity>);

#[derive(SceneComponent, Default, Clone)]
pub struct ObstacleBoundPoint;

impl ObstacleBoundPoint {
    fn scene() -> impl Scene {
        bsn! {
            DespawnOnExit<Screen>(Screen::Gameplay)
            RigidBody::Static
            Sensor
            Collider::sphere(0.1)
            CollisionLayers::new(GameLayer::ObstacleBoundPoints, GameLayer::Default)
            Transform
        }
    }
}

#[derive(Component, Default, Clone)]
pub struct Path {
    current: Vec3,
    next: Vec<Vec3>,
}

#[derive(Component, Clone)]
pub enum MoveTowards {
    Entity(Entity),
    Position(Vec3),
}

#[derive(Resource)]
struct Test {
    mesh: Handle<Mesh>,
    default: Handle<StandardMaterial>,
    valid: Handle<StandardMaterial>,
    invalid: Handle<StandardMaterial>,
}

impl FromWorld for Test {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.get_resource_mut::<Assets<Mesh>>().unwrap();
        let mesh = meshes.add(Mesh::from(Sphere::new(0.1)));
        let mut standard_materials = world
            .get_resource_mut::<Assets<StandardMaterial>>()
            .unwrap();
        let default_mat = standard_materials.add(StandardMaterial::default());
        let valid = standard_materials.add(StandardMaterial {
            base_color: palettes::tailwind::GREEN_500.into(),
            ..default()
        });
        let invalid = standard_materials.add(StandardMaterial {
            base_color: palettes::tailwind::RED_500.into(),
            ..default()
        });
        Self {
            mesh,
            default: default_mat,
            valid,
            invalid,
        }
    }
}

fn create_obstacle_bound_points(
    mut commands: Commands,
    navmeshes: Res<Assets<NavMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
    test: Res<Test>,
    s_navmesh: Single<(Entity, &ManagedNavMesh, Option<&mut NavBevyMesh>)>,
    q_obstacle_bound_points: Query<Entity, With<ObstacleBoundPoint>>,
    mut asset_events: MessageReader<AssetEvent<NavMesh>>,
    mut gizmos: Gizmos,
) {
    let (navmesh_entity, navmesh, nav_bevy_mesh) = s_navmesh.into_inner();
    let navmesh_id = navmesh.id();

    if !asset_events
        .read()
        .any(|event| event.is_added(navmesh_id) || event.is_modified(navmesh_id))
    {
        return;
    }

    let navmesh = navmeshes.get(navmesh_id).unwrap();

    let mut mesh = navmesh.to_mesh();

    mesh.compute_normals();

    if let Some(nav_bevy_mesh) = nav_bevy_mesh
        && let Some(previous_mesh) = meshes.get(nav_bevy_mesh.0.id())
        && mesh.eq(previous_mesh)
    {
        return;
    }

    for entity in q_obstacle_bound_points.iter() {
        commands.entity(entity).insert(DespawnNextTick);
    }

    let Some(indices) = mesh.indices() else {
        return;
    };

    let indices = indices.iter().collect::<Vec<_>>();

    let Some(VertexAttributeValues::Float32x3(verts)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };

    let Some(VertexAttributeValues::Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        return;
    };

    let mut triangles: Vec<[usize; 3]> = Vec::new();
    let mut index = 0;
    while index < indices.len() {
        triangles.push([indices[index], indices[index + 1], indices[index + 2]]);
        index += 3;
    }

    for (a, b) in triangles
        .iter()
        .fold(HashMap::new(), |mut acc, triangle| {
            for edge in triangle
                .iter()
                .cloned()
                .zip((0..3).map(|i| triangle[(i + 1) % 3]))
            {
                let edge_exists = acc.keys().any(|other_edge: &(usize, usize)| {
                    edge.0 == other_edge.0 && edge.1 == other_edge.1
                        || edge.0 == other_edge.1 && edge.1 == other_edge.0
                });

                if edge.0 > edge.1 {
                    acc.insert((edge.1, edge.0), (!edge_exists, edge));
                    continue;
                }

                acc.insert(edge, (!edge_exists, edge));
            }
            acc
        })
        .iter()
        .flat_map(|(_, (outer_edge, edge))| outer_edge.then_some(edge))
    {
        let vert_a = Vec3::from(*verts.get(*a).unwrap());
        let normal_a = Vec3::from(*normals.get(*a).unwrap());
        let vert_b = Vec3::from(*verts.get(*b).unwrap());
        let normal_b = Vec3::from(*normals.get(*a).unwrap());
        let avg_normal = (normal_a + normal_b) / 2.;

        let edge_normal = (vert_a - vert_b)
            .normalize()
            .rotate_axis(avg_normal, FRAC_PI_2);

        gizmos.line(
            (vert_a + vert_b) / 2.,
            (vert_a + vert_b) / 2. + edge_normal,
            palettes::tailwind::GREEN_500,
        );

        let distance = vert_a.distance(vert_b);
        let points = (distance / 0.5).floor() as i32;

        if points == 0 {
            continue;
        }

        for divisor in 0..=points {
            let point =
                (vert_a * divisor as f32 + vert_b * (points - divisor) as f32) / points as f32;

            commands.spawn_scene(bsn! {
                #ObstacleBoundPoint
                @ObstacleBoundPoint
                Transform::from_translation(point - edge_normal + Vec3::Y / 2.)
                Mesh3d({test.mesh.clone()})
                MeshMaterial3d<StandardMaterial>({test.default.clone()})
            });
        }
    }

    commands
        .entity(navmesh_entity)
        .insert(NavBevyMesh(meshes.add(mesh)));
}

fn check_obstacle_bound_points_in_perceived_player_sense(
    mut commands: Commands,
    test: Res<Test>,
    q_perceived_player: Query<
        (
            Instance<PerceivedPlayerSenor>,
            &GlobalTransform,
            &CollidingEntities,
        ),
        (Or<(Changed<GlobalTransform>, Changed<CollidingEntities>)>),
    >,
    q_obstacles: Query<Entity, With<Obstacle>>,
    mut q_obstacle_bound_points: Query<
        (&mut MeshMaterial3d<StandardMaterial>, &GlobalTransform),
        With<ObstacleBoundPoint>,
    >,
    q_occlusions: Query<(Entity, &OcclusionFrom, &OcclusionTo)>,
    spatial_query: SpatialQuery,
) {
    for (player, player_transform, colliding_entities) in q_perceived_player.iter() {
        for entity in colliding_entities.iter() {
            let Ok((mut material, transform)) = q_obstacle_bound_points.get_mut(*entity) else {
                continue;
            };

            let start = transform.translation() + Vec3::Y;
            let Ok(dir) =
                Dir3::new(player_transform.translation() - (transform.translation() + Vec3::Y))
            else {
                continue;
            };

            let Some(res) = spatial_query.cast_ray(
                start,
                dir,
                100.,
                false,
                &SpatialQueryFilter::from_mask([GameLayer::Obstacles, GameLayer::Player]),
            ) else {
                continue;
            };

            let Some(occlusion) = q_occlusions
                .iter()
                .find(|(_, occlusion_from, occlusion_to)| {
                    occlusion_from.0 == *entity && occlusion_to.0 == player.entity()
                })
            else {
                if q_obstacles.contains(res.entity) {
                    commands.spawn_scene(bsn! {
                        OcclusionFrom({*entity})
                        OcclusionTo({player.entity()})
                    });
                    material.0 = test.valid.clone();
                    continue;
                }

                material.0 = test.invalid.clone();
                continue;
            };

            if q_obstacles.contains(res.entity) {
                continue;
            }

            material.0 = test.invalid.clone();
            commands.entity(occlusion.0).despawn();
        }
    }
}

fn calculate_path_towards(
    mut commands: Commands,
    navmeshes: Res<Assets<NavMesh>>,
    s_navmesh: Single<(&GlobalTransform, &ManagedNavMesh)>,
    q_moving: Query<(Entity, &GlobalTransform, &MoveTowards, Has<Path>), With<RigidBody>>,
    q_targets: Query<(&GlobalTransform, Ref<GlobalTransform>)>,
) {
    let navmesh = navmeshes.get(s_navmesh.1.id()).unwrap();

    for (entity, pos, target_pos) in q_moving.iter().flat_map(
        |(entity, transform, move_towards, has_path)| match *move_towards {
            MoveTowards::Entity(target_entity) => match q_targets.get(target_entity) {
                Ok((target_transform, target_ref)) => (target_ref.is_changed() || !has_path)
                    .then_some((
                        entity,
                        transform.translation(),
                        target_transform.translation(),
                    )),
                Err(_) => None,
            },
            MoveTowards::Position(vec) if !has_path => Some((entity, transform.translation(), vec)),
            _ => None,
        },
    ) {
        let relative_player_position = (pos - s_navmesh.0.translation()).xz();
        let relative_cursor_position = (target_pos - s_navmesh.0.translation()).xz();

        let Some(path) = navmesh.path(relative_player_position, relative_cursor_position) else {
            continue;
        };

        let Some((first, remaining)) = path.path.split_first() else {
            continue;
        };

        let mut remaining = remaining
            .to_vec()
            .iter()
            .map(|vec| Vec3::new(vec.x, 0.0, vec.y))
            .collect::<Vec<_>>();
        remaining.reverse();
        let path = Path {
            current: Vec3::new(first.x, 0.0, first.y),
            next: remaining,
        };

        commands.entity(entity).insert(path);
    }
}

fn move_along_path(
    mut commands: Commands,
    s_navmesh: Single<&GlobalTransform, With<ManagedNavMesh>>,
    mut q_navigator: Query<
        (
            Entity,
            &mut Transform,
            &GlobalTransform,
            &mut Path,
            &mut LinearVelocity,
        ),
        With<RigidBody>,
    >,
) {
    for (entity, mut transform, global_transform, mut path, mut linear_velocity) in
        q_navigator.iter_mut()
    {
        let relative_transform =
            (global_transform.translation() - s_navmesh.translation()) * Vec3::new(1., 0., 1.);

        let mut towards = path.current - relative_transform;
        let direction = towards.normalize_or_zero();
        towards = towards.min(direction);
        let velocity = (towards * 3.).max(direction);

        if relative_transform.distance(path.current) < 0.05 {
            let Some(new_current) = path.next.pop() else {
                linear_velocity.0 = Vec3::ZERO;
                commands.entity(entity).remove::<Path>();
                continue;
            };

            path.current = new_current;
        }

        transform.look_to(direction, Vec3::Y);

        linear_velocity.0 = velocity;
    }
}

fn display_navigator_path(
    s_navmesh: Single<&GlobalTransform, With<ManagedNavMesh>>,
    q_navigator: Query<(&GlobalTransform, &Path)>,
    mut gizmos: Gizmos,
) {
    for (transform, path) in &q_navigator {
        let offset = s_navmesh.translation();
        let mut to_display = path
            .next
            .iter()
            .map(|translation| translation + offset)
            .collect::<Vec<_>>();
        to_display.push(path.current + offset);
        to_display.push(transform.translation() * Vec3::new(1.0, 0.0, 1.0));

        if !to_display.is_empty() {
            gizmos.linestrip(to_display, palettes::tailwind::FUCHSIA_500);
        }
    }
}

pub fn on_world_instance_ready_build_navmesh(
    _: On<WorldInstanceReady>,
    mut commands: Commands,
    meshes: Res<Assets<Mesh>>,
    s_ground: Single<(Entity, &Mesh3d), With<Ground>>,
) {
    let (entity, mesh) = s_ground.into_inner();

    let mesh = meshes.get(mesh.0.id()).unwrap();

    let navmesh = NavMesh::from_bevy_mesh(mesh).unwrap();

    let aabb = mesh.get_aabb().unwrap();

    let half_extent = aabb.half_extents.as_uvec3().max_element();
    let mut half_extent_power_2 = 2;

    while half_extent_power_2 < half_extent {
        half_extent_power_2 *= 2;
    }

    //let tree = Tree::new(half_extent_power_2, Some(4u32));

    commands
        .entity(entity)
        .apply_scene(bsn! {
            Children [
                #NavMesh
                NavMeshSettings {
                    fixed: Triangulation::from_mesh(navmesh.get().as_ref(), 0),
                    build_timeout: {Some(5.0)},
                    upward_shift: 0.5,
                    merge_steps: 2,
                    agent_radius: 0.5,
                }
                Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                NavMeshUpdateMode::Direct
            ]
        });
        //.insert(tree);
}
