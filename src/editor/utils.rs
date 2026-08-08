use bevy::camera::Camera;
use bevy::math::{Vec2, Vec3};
use bevy::prelude::GlobalTransform;

pub fn select_cell(
    camera: &Camera,
    global_transform: &GlobalTransform,
    cursor_position: Vec2,
) -> Option<Vec3> {
    let Ok(ray) = camera.viewport_to_world(global_transform, cursor_position) else {
        return None;
    };

    let ray_ground_hit = ray.origin - ray.direction * ray.origin.y / ray.direction.y;

    let cell = ray_ground_hit.floor();

    Some(cell)
}
