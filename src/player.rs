use crate::damage::Damage;
use crate::game::{DespawnAfter, GameLayer};
use crate::post_processing::PostProcessSettings;
use crate::projectile::{Projectile, ProjectileSpeed};
use crate::spawn::{SpawnOriginOf, SpawnOrigins, SpawnRate, SpawnTriggered};
use crate::weapon::{FromWeapon, Weapon, WeaponOf};
use crate::{ControlScheme, ControlSchemeConfig, lock_cursor};
use avian3d::prelude::{Collider, CollisionLayers, LayerMask, LockedAxes, SpatialQuery, SpatialQueryFilter};
use bevy::camera::visibility::RenderLayers;
use bevy::ecs::template::EntityTemplate;
use bevy::input::common_conditions::input_pressed;
use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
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
        .add_observer(add_player_weapon)
        .add_observer(apply_spin_left)
        .add_observer(apply_spin_right)
        .add_observer(apply_move)
        .add_observer(apply_shoot)
        .add_observer(stop_move)
        .add_observer(add_cursor)
        .add_systems(
            Update,
            (
                camera_follow_player,
                set_cursor_position,
                (
                    player_look_at_cursor,
                    weapon_look_at_target,
                    update_camera_frustum,
                ),
            )
                .chain()
                .before(lock_cursor),
        )
        .add_systems(
            Update,
            (
                set_player_weapon_fast.run_if(input_pressed(KeyCode::Digit1)),
                set_player_weapon_medium.run_if(input_pressed(KeyCode::Digit2)),
                set_player_weapon_slow.run_if(input_pressed(KeyCode::Digit3)),
            ),
        );
}

#[derive(Component, Reflect, Default, Clone, Debug)]
#[reflect(Component)]
#[require(CollisionLayers::new([GameLayer::Default, GameLayer::Player], GameLayer::Default))]
#[type_path = "api"]
pub struct Player;

#[derive(Component, Reflect, Default, Clone, Debug)]
#[reflect(Component)]
#[type_path = "api"]
pub struct WeaponAttachmentPoint;

#[derive(Component, Reflect, Default, Clone, Debug)]
#[reflect(Component)]
#[type_path = "api"]
#[require(RenderLayers::layer(0))]
pub struct PlayerCamera;

#[derive(Component, Reflect, Default, Clone, Debug)]
#[reflect(Component)]
#[type_path = "api"]
pub struct PlayerCameraPivot;

#[derive(Component, Default, Clone, Debug)]
pub struct Cursor;

#[derive(Component, Default, Clone, Debug)]
pub struct Target;

#[derive(InputAction)]
#[action_output(bool)]
struct SpinLeft;

#[derive(InputAction)]
#[action_output(bool)]
struct SpinRight;

#[derive(InputAction)]
#[action_output(bool)]
struct Shoot;

#[derive(InputAction)]
#[action_output(Vec2)]
struct Move;

fn cursor() -> impl Scene {
    bsn! {
        Name("Cursor")
        Cursor
        Transform
        Visibility
        Children [
            Target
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

fn weapon_fast(owner: Entity) -> impl Scene {
    let projectile: fn(Entity, &mut World) -> Box<dyn Scene> = |weapon, world| {
        Box::new(bsn! {
            @Projectile {
                @damage: {Damage {
                    sections: 1,
                    penetration: 20
                }},
                @hit_sound_path: "audio/sound_effects/rifle_hit.wav"
            }
            DespawnAfter(Timer::from_seconds(2., TimerMode::Once))
        })
    };

    bsn! {
        #Weapon
        WeaponOf(owner)
        WorldAssetRoot("weapon.gltf#Scene0")
        @Weapon {
            @spawn: projectile,
            @fire_sound_path: "audio/sound_effects/rifle.wav"
        }
        ProjectileSpeed(40.)
        SpawnRate {
            rate: Duration::from_millis(100)
        }
        Children [
            SpawnOriginOf(#Weapon)
            Transform {
                translation: Vec3 {
                    z: -0.3
                }
            }
        ]
    }
}

fn weapon_medium(owner: Entity) -> impl Scene {
    let projectile: fn(Entity, &mut World) -> Box<dyn Scene> = |weapon, world| {
        Box::new(bsn! {
            @Projectile
            DespawnAfter(Timer::from_seconds(2., TimerMode::Once))
        })
    };

    bsn! {
        #Weapon
        WeaponOf(owner)
        WorldAssetRoot("weapon.gltf#Scene0")
        @Weapon {
            @spawn: projectile
        }
        ProjectileSpeed(40.)
        SpawnRate {
            rate: Duration::from_millis(500)
        }
        Children [
            SpawnOriginOf(#Weapon)
            Transform {
                translation: Vec3 {
                    z: -0.3
                }
            }
        ]
    }
}

fn weapon_slow(owner: Entity) -> impl Scene {
    let projectile: fn(Entity, &mut World) -> Box<dyn Scene> = |weapon, world| {
        Box::new(bsn! {
            @Projectile {
                @damage: {Damage {
                    sections: 2,
                    penetration: 200
                }}
            }
            DespawnAfter(Timer::from_seconds(2., TimerMode::Once))
        })
    };

    bsn! {
        #Weapon
        WeaponOf(owner)
        WorldAssetRoot("weapon.gltf#Scene0")
        @Weapon {
            @spawn: projectile,
            @fire_sound_path: "audio/sound_effects/tank_fire_heavy.wav"
        }
        ProjectileSpeed(40.)
        SpawnRate {
            rate: Duration::from_millis(2000)
        }
        Children [
            SpawnOriginOf(#Weapon)
            Transform {
                translation: Vec3 {
                    z: -0.3
                }
            }
        ]
    }
}

fn add_cursor(camera_pivot: On<Add<PlayerCameraPivot>>, mut commands: Commands) {
    commands
        .entity(camera_pivot.entity)
        .with_children(|parent| {
            parent.spawn_empty().apply_scene(cursor());
        });
}

fn add_player_tnua(
    player: On<Add<Player>>,
    mut commands: Commands,
    mut control_scheme_configs: ResMut<Assets<ControlSchemeConfig>>,
) {
    commands.entity(player.entity).insert((
        TnuaController::<ControlScheme>::default(),
        TnuaConfig::<ControlScheme>(control_scheme_configs.add(ControlSchemeConfig {
            basis: TnuaBuiltinWalkConfig {
                float_height: 1.5,
                speed: 5.,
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

fn add_player_controls(player: On<Add<Player>>, mut commands: Commands) {
    commands.entity(player.entity).apply_scene(bsn! {
        Actions<Player> [
            Action::<SpinLeft>::new()
            Bindings [
                Binding(KeyCode::KeyQ)
            ]
            --
            Action::<SpinRight>::new()
            Bindings [
                Binding(KeyCode::KeyE)
            ]
            --
            Action::<Shoot>::new()
            Bindings [
                Binding(MouseButton::Left)
            ]
            --
            Action::<Move>::new()
            Bindings [
                {preset::cardinal::wasd_keys()}
            ]
        ]
    });
}

fn add_player_weapon(
    player: On<Add<Player>>,
    mut commands: Commands,
    children: Query<&Children>,
    q_weapon_attachment_points: Query<Entity, With<WeaponAttachmentPoint>>,
) {
    for entity in q_weapon_attachment_points.iter().filter(|entity| {
        children
            .iter_descendants(player.entity)
            .any(|decendent| decendent == *entity)
    }) {
        commands.entity(entity).apply_scene(bsn! {
            Children [
                @weapon_fast(player.entity)
            ]
        });
    }
}

fn set_player_weapon_fast(
    mut commands: Commands,
    s_player: Single<Entity, With<Player>>,
    children: Query<&Children>,
    q_weapon_attachment_points: Query<Entity, With<WeaponAttachmentPoint>>,
) {
    for entity in q_weapon_attachment_points.iter().filter(|entity| {
        children
            .iter_descendants(s_player.entity())
            .any(|decendent| decendent == *entity)
    }) {
        commands
            .entity(entity)
            .despawn_children()
            .apply_scene(bsn! {
                Children [
                    @weapon_fast(s_player.entity())
                ]
            });
    }
}

fn set_player_weapon_medium(
    mut commands: Commands,
    s_player: Single<Entity, With<Player>>,
    children: Query<&Children>,
    q_weapon_attachment_points: Query<Entity, With<WeaponAttachmentPoint>>,
) {
    for entity in q_weapon_attachment_points.iter().filter(|entity| {
        children
            .iter_descendants(s_player.entity())
            .any(|decendent| decendent == *entity)
    }) {
        commands
            .entity(entity)
            .despawn_children()
            .apply_scene(bsn! {
                Children [
                    @weapon_medium(s_player.entity())
                ]
            });
    }
}

fn set_player_weapon_slow(
    mut commands: Commands,
    s_player: Single<Entity, With<Player>>,
    children: Query<&Children>,
    q_weapon_attachment_points: Query<Entity, With<WeaponAttachmentPoint>>,
) {
    for entity in q_weapon_attachment_points.iter().filter(|entity| {
        children
            .iter_descendants(s_player.entity())
            .any(|decendent| decendent == *entity)
    }) {
        commands
            .entity(entity)
            .despawn_children()
            .apply_scene(bsn! {
                Children [
                    @weapon_slow(s_player.entity())
                ]
            });
    }
}

fn apply_spin_left(
    _: On<Fire<SpinLeft>>,
    mut commands: Commands,
    s_camera_pivot: Single<(Entity, &Transform), (With<PlayerCameraPivot>, Without<TweenAnim>)>,
) {
    let current_rotation = s_camera_pivot.1.rotation.to_scaled_axis().y;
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
    s_camera_pivot: Single<&Transform, With<PlayerCameraPivot>>,
    mut q_controllers: Query<&mut TnuaController<ControlScheme>>,
) {
    let Ok(mut controller) = q_controllers.get_mut(movable.context) else {
        return;
    };

    let direction =
        s_camera_pivot.rotation * Vec3::new(movable.value.x, 0., -movable.value.y).normalize();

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
    s_camera_pivot: Single<&GlobalTransform, With<PlayerCameraPivot>>,
    s_cursor: Single<(&mut Transform, &GlobalTransform), With<Cursor>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    spatial_query: SpatialQuery,
) {
    let (mut transform, global_transform) = s_cursor.into_inner();
    let mut cursor_movement_direction = Vec2::ZERO;

    for mouse_motion in mouse_motion.read() {
        cursor_movement_direction += mouse_motion.delta;
    }

    let current_cursor_viewport_position = s_camera
        .0
        .world_to_viewport(s_camera.1, global_transform.translation())
        .unwrap_or(s_window.size() / 2.);

    let next_cursor_viewport_position =
        current_cursor_viewport_position + cursor_movement_direction * 10. * time.delta_secs();

    let Ok(ray) = s_camera
        .0
        .viewport_to_world(s_camera.1, next_cursor_viewport_position)
    else {
        return;
    };

    let global_translation;
    if let Some(res) = spatial_query.cast_ray(
        ray.origin,
        ray.direction,
        100.,
        false,
        &SpatialQueryFilter::from_mask(GameLayer::Ground),
    ) {
        global_translation = ray.origin + ray.direction * res.distance;
    } else {
        global_translation = ray.origin + ray.direction * 10.;
    };

    let mut translation = global_translation - s_camera_pivot.translation();
    let (axis, angle) = s_camera_pivot.rotation().to_axis_angle();
    translation = translation.rotate_axis(axis, -angle);

    transform.translation = translation;
}

fn update_camera_frustum(
    time: Res<Time>,
    s_window: Single<&Window>,
    s_camera: Single<(&GlobalTransform, &Camera), With<PlayerCamera>>,
    s_cursor: Single<&GlobalTransform, With<Cursor>>,
    mut q_projections: Query<&mut Projection, Or<(With<PlayerCamera>, With<PostProcessSettings>)>>,
) {
    let (global_transform, camera) = s_camera.into_inner();

    let cursor_pos = camera
        .world_to_viewport(global_transform, s_cursor.translation())
        .unwrap_or(s_window.size() / 2.);

    let max_frustum = Aabb2d::new(s_window.size() / 2., s_window.size() * 0.35);

    let min_frustum = Aabb2d::new(s_window.size() / 2., s_window.size() * 0.1);

    let cursor_aabb = Aabb2d::new(cursor_pos, Vec2::ZERO);

    for mut projection in q_projections.iter_mut() {
        let Projection::Perspective(ref mut projection) = *projection else {
            continue;
        };

        if max_frustum.contains(&cursor_aabb) {
            if min_frustum.contains(&cursor_aabb) {
                projection.fov = (projection.fov - 1. * time.delta_secs()).max(PI / 4.);
            }

            continue;
        }

        projection.fov = (projection.fov + 1. * time.delta_secs()).min(PI / 2.);
    }
}

fn player_look_at_cursor(
    mut s_player: Single<(&mut Transform, &GlobalTransform), With<Player>>,
    s_cursor: Single<&GlobalTransform, With<Cursor>>,
) {
    let distance = s_cursor.translation() - s_player.1.translation();
    let direction = Dir3::from_xyz(distance.x, 0., distance.z).unwrap_or(Dir3::X);
    let new_transform = s_player.0.looking_to(direction, Dir3::Y);
    *s_player.0 = new_transform;
}

fn weapon_look_at_target(
    s_player: Single<(Entity, &GlobalTransform), With<Player>>,
    mut q_weapons: Query<(&mut Transform, &GlobalTransform, &WeaponOf)>,
    s_target: Single<&GlobalTransform, With<Target>>,
) {
    let (axis, angle) = s_player.1.rotation().to_axis_angle();

    for (mut transform, global_transform) in
        q_weapons
            .iter_mut()
            .flat_map(|(transform, global_transform, weapon_of)| {
                (weapon_of.0 == s_player.0).then_some((transform, global_transform))
            })
    {
        let distance =
            (s_target.translation() - global_transform.translation()).rotate_axis(axis, -angle);
        let direction = Dir3::new(distance).unwrap_or(Dir3::X);
        let new_transform = transform.looking_to(direction, Dir3::Y);
        *transform = new_transform;
    }
}

fn apply_shoot(
    _: On<Fire<Shoot>>,
    mut commands: Commands,
    mut gizmos: Gizmos,
    s_player: Single<Entity, With<Player>>,
    q_weapons: Query<(Entity, &SpawnOrigins, &WeaponOf)>,
    q_spawn_origins: Query<&GlobalTransform, With<SpawnOriginOf>>,
) {
    for (weapon, transforms) in q_weapons
        .iter()
        .flat_map(|(entity, spawn_origins, weapon_of)| {
            (weapon_of.0 == s_player.entity()).then_some((
                entity,
                spawn_origins
                    .iter()
                    .flat_map(|entity| q_spawn_origins.get(entity)),
            ))
        })
    {
        for transform in transforms {
            gizmos.ray(
                transform.translation(),
                transform.forward() * 100.,
                Color::BLACK,
            )
        }

        commands.trigger(SpawnTriggered::<FromWeapon>::new(weapon));
    }
}
