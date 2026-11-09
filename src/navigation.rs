use crate::map::Ground;
use crate::player::{Cursor, Player};
use avian3d::prelude::{LinearVelocity, RigidBody};
use bevy::color::palettes;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use bevy_enhanced_input::prelude::*;
use std::collections::{HashMap, HashSet};
use std::f32::consts::FRAC_PI_2;
use std::hash::Hash;
use vleue_navigator::prelude::{ManagedNavMesh, NavMeshSettings, NavMeshUpdateMode};
use vleue_navigator::{NavMesh, NavMeshDebug, Triangulation};

pub fn plugin(app: &mut App) {
    app.add_observer(add_player_navigation_controls)
        .add_observer(get_path)
        .add_systems(
            Update,
            (
                create_obstacle_bound_points,
                calculate_path_towards,
                display_navigator_path,
                move_along_path,
            ),
        );
}

#[derive(InputAction)]
#[action_output(bool)]
struct GetPath;

#[derive(Component, Reflect, Default, Clone, Debug)]
#[reflect(Component)]
#[type_path = "api"]
pub struct Obstacle;

#[derive(Component, Default, Clone)]
struct Path {
    current: Vec3,
    next: Vec<Vec3>,
}

#[derive(Component, FromTemplate)]
pub struct MoveTowards(pub Entity);

fn add_player_navigation_controls(player: On<Add<Player>>, mut commands: Commands) {
    let action_of = ActionOf::<Player>::new({ player.entity });
    commands.spawn_scene(bsn! {
        action_of
        Action::<GetPath>::new()
        Bindings [
            Binding(MouseButton::Right)
        ]
    });
}

fn create_obstacle_bound_points(
    navmeshes: Res<Assets<NavMesh>>,
    s_navmesh: Single<&ManagedNavMesh>,
    mut asset_events: MessageReader<AssetEvent<NavMesh>>,
    mut gizmos: Gizmos,
) {
    /*if !asset_events.read().any(|event| {
        matches!(event, AssetEvent::Added { .. }) || matches!(event, AssetEvent::Modified { .. })
    }) {
        return;
    }*/

    let navmesh = navmeshes.get(s_navmesh.id()).unwrap();

    let mut mesh = navmesh.to_mesh();

    let mut normal_map: HashMap<usize, Vec<Vec3>> = HashMap::new();

    let Some(indices) = mesh.indices() else {
        return;
    };

    let indices = indices.iter().collect::<Vec<_>>();

    let Some(VertexAttributeValues::Float32x3(verts)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };

    let mut triangles: Vec<[usize; 3]> = Vec::new();
    let mut index = 0;
    while index < indices.len() {
        triangles.push([indices[index], indices[index + 1], indices[index + 2]]);
        index += 3;
    }

    for triangle in triangles.iter() {
        /*for (a, b) in (0..3).zip((0..3).map(|i| (i + 1) % 3)) {
            let vert_a = Vec3::from(verts[triangle[a]]);
            let vert_b = Vec3::from(verts[triangle[b]]);
            let normal = (vert_a - vert_b).normalize().xz().perp();
            let normal = Vec3::new(normal.x, 0.0, normal.y);

            gizmos.line(
                (vert_a + vert_b) / 2.,
                (vert_a + vert_b) / 2. + normal,
                palettes::tailwind::GREEN_500,
            );

            let Some(normals) = normal_map.get_mut(&triangle[a]) else {
                normal_map.insert(triangle[a], vec![normal]);
                continue;
            };

            normals.push(normal);
        }*/

        /*for index in 0..3 {
            let vert = Vec3::from(verts[triangle[index]]);
            let other = (0..3)
                .skip(index)
                .map(|i| Vec3::from(verts[triangle[i]]))
                .reduce(|acc, vert| acc + vert)
                .unwrap()
                / 2.;

            let normal = (vert - other).normalize();

            let Some(normals) = normal_map.get_mut(&triangle[index]) else {
                normal_map.insert(triangle[index], vec![normal]);
                continue;
            };

            normals.push(normal);
        }*/
    }

    let normals = normal_map
        .into_iter()
        .map(|(index, normals)| (index, normals.iter().sum::<Vec3>() / normals.len() as f32))
        .collect::<HashMap<_, _>>();

    let mut edges = triangles
        .iter()
        .fold(HashMap::new(), |mut acc, triangle| {
            for edge in triangle
                .iter()
                .cloned()
                .zip((0..3).map(|i| triangle[(i + 1) % 3]))
            {
                let edge_exists = acc.keys().any(|other_edge: &(usize, usize)| {
                    edge.0 == other_edge.0 && edge.1 == other_edge.1
                });
                acc.insert(edge, !edge_exists);
            }
            return acc;
        })
        .into_iter()
        .flat_map(|(edge, outer_edge)| outer_edge.then_some(edge))
        .collect::<HashMap<_, _>>();

    for (a, b) in edges.iter() {
        let vert_a = Vec3::from(*verts.get(*a).unwrap());
        //let normal = normals.get(a).unwrap();
        let vert_b = Vec3::from(*verts.get(*b).unwrap());
        //let next_normal = normals.get(b).unwrap();
        //let avg_normal = (next_normal + normal) / 2.;

        let normal = (vert_a - vert_b).normalize().xz().perp();
        let normal = Vec3::new(normal.x, 0.0, normal.y);

        gizmos.line(
            (vert_a + vert_b) / 2.,
            (vert_a + vert_b) / 2. + normal,
            palettes::tailwind::GREEN_500,
        );

        for divisor in 0..5 {
            let point = (vert_a * divisor as f32 + vert_b * (5 - divisor) as f32) / 5.;

            gizmos.circle(point - normal, 0.1, palettes::tailwind::RED_500);
        }
    }
}

fn get_path(
    _: On<Fire<GetPath>>,
    mut commands: Commands,
    navmeshes: Res<Assets<NavMesh>>,
    s_navmesh: Single<(&GlobalTransform, &ManagedNavMesh)>,
    s_player: Single<(Entity, &GlobalTransform), With<Player>>,
    s_cursor: Single<&GlobalTransform, With<Cursor>>,
) {
    let navmesh = navmeshes.get(s_navmesh.1.id()).unwrap();

    let relative_player_position = (s_player.1.translation() - s_navmesh.0.translation()).xz();
    let relative_cursor_position = (s_cursor.translation() - s_navmesh.0.translation()).xz();

    let Some(path) = navmesh.path(relative_player_position, relative_cursor_position) else {
        return;
    };

    let Some((first, remaining)) = path.path.split_first() else {
        return;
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

    commands.entity(s_player.0).insert(path);
}

fn calculate_path_towards(
    mut commands: Commands,
    navmeshes: Res<Assets<NavMesh>>,
    s_navmesh: Single<(&GlobalTransform, &ManagedNavMesh)>,
    q_moving: Query<(Entity, &GlobalTransform, &MoveTowards, Has<Path>), With<RigidBody>>,
    q_targets: Query<(&GlobalTransform, Ref<GlobalTransform>)>,
) {
    let navmesh = navmeshes.get(s_navmesh.1.id()).unwrap();

    for (entity, transform, target_transform) in
        q_moving
            .iter()
            .flat_map(|(entity, transform, move_towards, has_path)| {
                match q_targets.get(move_towards.0) {
                    Ok((target_transform, target_ref)) => (target_ref.is_changed() || !has_path)
                        .then_some((entity, transform, target_transform)),
                    Err(_) => None,
                }
            })
    {
        let relative_player_position = (transform.translation() - s_navmesh.0.translation()).xz();
        let relative_cursor_position =
            (target_transform.translation() - s_navmesh.0.translation()).xz();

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
    mut q_navigator: Query<(Entity, &GlobalTransform, &mut Path), With<RigidBody>>,
) {
    for (entity, transform, mut path) in q_navigator.iter_mut() {
        let relative_transform = (transform.translation() - s_navmesh.translation());

        if relative_transform.distance(path.current) < 0.5 {
            let Some(new_current) = path.next.pop() else {
                commands.entity(entity).remove::<(Path, LinearVelocity)>();
                continue;
            };

            path.current = new_current;
        }

        let direction = (path.current * Vec3::new(1., 0., 1.)
            - relative_transform * Vec3::new(1., 0., 1.))
        .normalize();

        commands
            .entity(entity)
            .insert(LinearVelocity(direction * 3.));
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
    info!("Building navmesh");

    let navmesh =
        vleue_navigator::NavMesh::from_bevy_mesh(meshes.get(s_ground.1.0.id()).unwrap()).unwrap();

    let debug = NavMeshDebug(palettes::tailwind::RED_400.into());

    commands.entity(s_ground.0).apply_scene(bsn! {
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
            debug
        ]
    });
}
