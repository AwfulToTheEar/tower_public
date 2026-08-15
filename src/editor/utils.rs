use crate::world::GroundPlain;
use avian3d::prelude::*;
use bevy::prelude::*;

pub fn select_point(
    camera: &Camera,
    global_transform: &GlobalTransform,
    cursor_position: Vec2,
    ground_plain: GroundPlain,
    distance_to_ground: i32,
) -> Option<Vec3> {
    if !camera.logical_viewport_rect()?.contains(cursor_position) {
        return None;
    }

    let Ok(ray) = camera.viewport_to_world(global_transform, cursor_position) else {
        return None;
    };

    let normal = ground_plain.normal();

    Some(
        ray.origin
            + ray.direction * (ray.origin * normal - normal * distance_to_ground as f32).length()
                / (ray.direction.as_vec3() * normal).length(),
    )
}

pub fn select_entity(
    spatial_query: SpatialQuery,
    camera: &Camera,
    global_transform: &GlobalTransform,
    cursor_position: Vec2,
) -> Option<Entity>{
    let ray = camera.viewport_to_world(global_transform, cursor_position).ok()?;

    spatial_query.cast_ray(
        ray.origin,
        ray.direction,
        100.,
        false,
        &SpatialQueryFilter::default(),
    ).map(|res| res.entity)
}

pub fn select_cell(
    camera: &Camera,
    global_transform: &GlobalTransform,
    cursor_position: Vec2,
    ground_plain: GroundPlain,
    distance_to_ground: i32,
) -> Option<Vec3> {
    let ray_ground_hit = select_point(camera, global_transform, cursor_position, ground_plain, distance_to_ground)?;

    let normal_axis = ground_plain.normal().abs();

    let mut cell = ray_ground_hit.floor() * (Vec3::ONE - normal_axis)
        + normal_axis * distance_to_ground as f32;

    if ground_plain.normal() != Vec3::Y && distance_to_ground == 0 {
        cell += ground_plain.normal();
    }

    Some(cell)
}

pub fn select_cell_physics(
    spatial_query: SpatialQuery,
    targets: Query<&GlobalTransform, With<Collider>>,
    camera: &Camera,
    global_transform: &GlobalTransform,
    cursor_position: Vec2,
    ground_plain: GroundPlain,
    distance_to_ground: i32,
    select_hit: bool,
) -> Option<Vec3> {
    let Ok(ray) = camera.viewport_to_world(global_transform, cursor_position) else {
        return None;
    };

    let query = spatial_query.cast_ray(
        ray.origin,
        ray.direction,
        100.,
        false,
        &SpatialQueryFilter::default(),
    );

    let Some(res) = query else {
        return select_cell(
            camera,
            global_transform,
            cursor_position,
            ground_plain,
            distance_to_ground,
        );
    };

    if select_hit {
        return targets
            .get(res.entity)
            .ok()
            .map(|transform| transform.translation().floor());
    }

    let target_transform = targets.get(res.entity).ok()?;

    let hit = (ray.origin + ray.direction * res.distance).floor();

    if target_transform.translation().floor().distance(hit).floor() == 1. {
        return Some(hit);
    }

    Some(hit + res.normal)
}

pub fn select_cell_locked(
    camera: &Camera,
    global_transform: &GlobalTransform,
    cursor_position: Vec2,
    ground_plain: GroundPlain,
    base: Vec3,
) -> Option<Vec3> {
    let right_axis = ground_plain.right().abs();
    let forward_axis = ground_plain.forward().abs();

    select_cell(
        camera,
        global_transform,
        cursor_position,
        GroundPlain::from(forward_axis),
        (base * forward_axis).element_sum() as i32,
    )
    .map(|cell| (cell * (Vec3::ONE - right_axis)) + base * right_axis)
}
