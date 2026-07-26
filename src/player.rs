use crate::{ControlScheme, ControlSchemeConfig};
use avian3d::prelude::{Collider, LayerMask, LockedAxes, SpatialQuery, SpatialQueryFilter};
use bevy::math::bounding::{Aabb2d, BoundingVolume};
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;
use bevy_tnua::builtins::{TnuaBuiltinCrouchConfig, TnuaBuiltinWalkConfig};
use bevy_tnua::prelude::*;
use bevy_tnua_avian3d::prelude::*;
use bevy_tweening::lens::TransformRotateAxisLens;
use bevy_tweening::{Tween, TweenAnim};
use std::f32::consts::PI;
use std::time::Duration;

pub fn plugin(app: &mut App) {
    app.add_input_context::<Player>()
        .add_observer(add_player_controls)
        .add_observer(add_player_tnua)
        .add_observer(apply_spin_left)
        .add_observer(apply_spin_right)
        .add_observer(apply_move)
        .add_observer(stop_move)
        .add_systems(Startup, cursor.spawn())
        .add_systems(
            Update,
            (
                camera_follow_player,
                set_cursor_position,
                update_camera_frustum,
            )
                .chain(),
        );
}

#[derive(Component, Reflect, Default, Clone, Debug)]
#[reflect(Component)]
#[type_path = "api"]
pub struct Player;

#[derive(Component, Reflect, Default, Clone, Debug)]
#[reflect(Component)]
#[type_path = "api"]
pub struct PlayerCamera;

#[derive(Component, Reflect, Default, Clone, Debug)]
#[reflect(Component)]
#[type_path = "api"]
pub struct PlayerCameraPivot;

#[derive(Component, Default, Clone, Debug)]
pub struct Cursor;

#[derive(Component, Default, Clone, Debug)]
pub struct PreviousCursorViewportPosition(Option<Vec2>);

#[derive(InputAction)]
#[action_output(bool)]
struct SpinLeft;

#[derive(InputAction)]
#[action_output(bool)]
struct SpinRight;

#[derive(InputAction)]
#[action_output(Vec2)]
struct Move;

fn cursor() -> impl Scene {
    bsn! {
        Name("Cursor")
        Cursor
        PreviousCursorViewportPosition
        Transform
        Children [
            Transform {
                translation: Vec3 {
                    y: 1.
                }
            }
            Mesh3d(asset_value(Sphere::new(0.1)))
            MeshMaterial3d<StandardMaterial>(asset_value(StandardMaterial::default()))
        ]
    }
}

fn add_player_tnua(
    player: On<Add, Player>,
    mut commands: Commands,
    mut control_scheme_configs: ResMut<Assets<ControlSchemeConfig>>,
) {
    commands.entity(player.entity).insert((
        TnuaController::<ControlScheme>::default(),
        TnuaConfig::<ControlScheme>(control_scheme_configs.add(ControlSchemeConfig {
            basis: TnuaBuiltinWalkConfig {
                float_height: 1.5,
                ..Default::default()
            },
            crouch: TnuaBuiltinCrouchConfig {
                ..Default::default()
            },
        })),
        TnuaAvian3dSensorShape(Collider::cylinder(0.49, 0.0)),
        LockedAxes::ROTATION_LOCKED,
    ));
}

fn add_player_controls(player: On<Add, Player>, mut commands: Commands) {
    commands.entity(player.entity).insert(actions!(Player[
        (
            Action::<SpinLeft>::new(),
            bindings![KeyCode::KeyQ],
        ),
        (
            Action::<SpinRight>::new(),
            bindings![KeyCode::KeyE],
        ),
        (
            Action::<Move>::new(),
            Bindings::spawn(
                Cardinal::wasd_keys(),
            )
        )
    ]));
}

fn apply_spin_left(
    _: On<Fire<SpinLeft>>,
    mut commands: Commands,
    s_camera_pivot: Single<(Entity, &Transform), (With<PlayerCameraPivot>, Without<TweenAnim>)>,
) {
    let current_rotation = s_camera_pivot.1.rotation.to_scaled_axis().y;
    info!("{:?}", current_rotation);
    let tween = Tween::new(
        EaseFunction::QuadraticInOut,
        Duration::from_millis(350),
        TransformRotateAxisLens {
            axis: Vec3::Y,
            start: current_rotation,
            end: (current_rotation + (PI / 2.)),
        },
    );

    commands
        .entity(s_camera_pivot.0)
        .insert(TweenAnim::new(tween));
}

fn apply_spin_right(
    _: On<Fire<SpinRight>>,
    mut commands: Commands,
    s_camera_pivot: Single<(Entity, &Transform), (With<PlayerCameraPivot>, Without<TweenAnim>)>,
) {
    let current_rotation = s_camera_pivot.1.rotation.to_scaled_axis().y;
    info!("{:?}", current_rotation);
    let tween = Tween::new(
        EaseFunction::QuadraticInOut,
        Duration::from_millis(350),
        TransformRotateAxisLens {
            axis: Vec3::Y,
            start: current_rotation,
            end: (current_rotation - (PI / 2.)),
        },
    );

    commands
        .entity(s_camera_pivot.0)
        .insert(TweenAnim::new(tween));
}

fn apply_move(
    movable: On<Fire<Move>>,
    mut q_controllers: Query<&mut TnuaController<ControlScheme>>,
) {
    let Ok(mut controller) = q_controllers.get_mut(movable.context) else {
        return;
    };

    let direction = Vec3::new(movable.value.x, 0., -movable.value.y).normalize();

    controller.basis = TnuaBuiltinWalk {
        desired_motion: direction,
        ..Default::default()
    };
}

fn stop_move(
    movable: On<Complete<Move>>,
    mut q_controllers: Query<&mut TnuaController<ControlScheme>>,
) {
    let Ok(mut controller) = q_controllers.get_mut(movable.context) else {
        return;
    };

    controller.basis = TnuaBuiltinWalk {
        desired_motion: Vec3::ZERO,
        ..Default::default()
    };
}

fn camera_follow_player(
    mut s_camera_pivot: Single<&mut Transform, With<PlayerCameraPivot>>,
    s_player: Single<&Transform, (With<Player>, Without<PlayerCameraPivot>)>,
) {
    let distance = s_camera_pivot.translation.distance(s_player.translation);
    if distance < 5. {
        return;
    }

    let direction = (s_player.translation - s_camera_pivot.translation).normalize();
    s_camera_pivot.translation += direction * (distance - 5.);
}

fn set_cursor_position(
    time: Res<Time>,
    s_window: Single<&Window>,
    s_camera: Single<(&Camera, &GlobalTransform), With<PlayerCamera>>,
    mut s_cursor: Single<(&mut Transform, &mut PreviousCursorViewportPosition), With<Cursor>>,
    spatial_query: SpatialQuery,
) {
    let previous_cursor_viewport_position = s_cursor.1.0.get_or_insert(s_window.size() / 2.);
    let cursor_viewport_position = s_window.cursor_position().unwrap_or(s_window.size() / 2.);
    let cursor_movement_direction =
        (cursor_viewport_position - *previous_cursor_viewport_position).normalize();
    *previous_cursor_viewport_position = cursor_viewport_position;
    let current_cursor_viewport_position = s_camera
        .0
        .world_to_viewport(s_camera.1, s_cursor.0.translation)
        .unwrap_or(s_window.size() / 2.);

    let next_cursor_viewport_position =
        current_cursor_viewport_position + cursor_movement_direction * 500. * time.delta_secs();

    let Ok(ray) = s_camera
        .0
        .viewport_to_world(s_camera.1, next_cursor_viewport_position)
    else {
        return;
    };

    let Some(res) = spatial_query.cast_ray(
        ray.origin,
        ray.direction,
        100.,
        false,
        &SpatialQueryFilter::from_mask(LayerMask(1)),
    ) else {
        s_cursor.0.translation = ray.origin + ray.direction * 10.;
        return;
    };

    s_cursor.0.translation = ray.origin + ray.direction * res.distance;
}

fn update_camera_frustum(
    time: Res<Time>,
    s_window: Single<&Window>,
    s_camera: Single<(&GlobalTransform, &Camera, &mut Projection), With<PlayerCamera>>,
    s_cursor: Single<&Transform, With<Cursor>>,
) {
    let (global_transform, camera, mut projection) = s_camera.into_inner();

    let Projection::Perspective(ref mut projection) = *projection else {
        return;
    };

    let cursor_pos = camera
        .world_to_viewport(global_transform, s_cursor.translation)
        .unwrap_or(s_window.size() / 2.);

    let max_frustum = Aabb2d::new(s_window.size() / 2., s_window.size() * 0.35);

    let min_frustum = Aabb2d::new(s_window.size() / 2., s_window.size() * 0.1);

    let cursor_aabb = Aabb2d::new(cursor_pos, Vec2::ZERO);

    if max_frustum.contains(&cursor_aabb) {
        if min_frustum.contains(&cursor_aabb) {
            projection.fov = (projection.fov - 1. * time.delta_secs()).max(PI / 4.);
        }

        return;
    }

    projection.fov = (projection.fov + 1. * time.delta_secs()).min(PI / 2.);
}
