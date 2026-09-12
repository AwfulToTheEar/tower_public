use std::marker::PhantomData;
use crate::world::MainCamera;
use avian3d::prelude::LinearVelocity;
use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use bevy_enhanced_input::prelude::*;

pub fn plugin<M: Send + Sync + 'static + Unpin>(app: &mut App) {
    app.add_input_context::<FlyCam<M>>()
        .init_resource::<FlyCamSettings>()
        .add_observer(add_fly_cam_controls::<M>)
        .add_observer(remove_fly_cam_controls::<M>)
        .add_observer(apply_move::<M>)
        .add_observer(stop_move::<M>)
        .add_observer(apply_rotate::<M>)
        .add_systems(Update, (trigger_rotate::<M>, toggle_cursor::<M>, reset_velocity::<M>));
}

#[derive(Resource)]
struct FlyCamSettings {
    movement_speed: f32,
    sensitivity: f32,
}

impl Default for FlyCamSettings {
    fn default() -> Self {
        Self {
            movement_speed: 50.,
            sensitivity: 0.12,
        }
    }
}

#[derive(Component, Default, Clone)]
pub struct FlyCam<M>(PhantomData<M>);

#[derive(InputAction)]
#[action_output(Vec3)]
struct Move;

#[derive(InputAction)]
#[action_output(Vec2)]
struct Rotate;

fn add_fly_cam_controls<M: Send + Sync + 'static>(event: On<Add, FlyCam<M>>, mut commands: Commands) {
    commands.entity(event.entity).insert(actions!(
        FlyCam<M>[(
            Action::<Move>::new(),
            Bindings::spawn(Spatial::new(
                KeyCode::KeyW,
                KeyCode::KeyS,
                KeyCode::KeyA,
                KeyCode::KeyD,
                KeyCode::Space,
                KeyCode::ControlLeft,
            )),
        ), Action::<Rotate>::new()]
    ));
}

fn remove_fly_cam_controls<M: Send + Sync + 'static>(event: On<Remove, FlyCam<M>>, mut commands: Commands) {
    commands
        .entity(event.entity)
        .despawn_related::<Actions<FlyCam<M>>>();
}

fn toggle_cursor<M: Send + Sync + 'static>(
    s_fly_cam_activity: Single<&ContextActivity<FlyCam<M>>, Changed<ContextActivity<FlyCam<M>>>>,
    mut primary_cursor_options: Single<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if ***s_fly_cam_activity {
        primary_cursor_options.grab_mode = CursorGrabMode::Locked;
        primary_cursor_options.visible = false;
        return;
    }

    primary_cursor_options.grab_mode = CursorGrabMode::None;
    primary_cursor_options.visible = true;
}

fn reset_velocity<M: Send + Sync + 'static>(
    s_fly_cam: Single<
        (&mut LinearVelocity, &ContextActivity<FlyCam<M>>),
        Changed<ContextActivity<FlyCam<M>>>,
    >,
) {
    let (mut velocity, activity) = s_fly_cam.into_inner();

    if !**activity {
        return;
    }

    velocity.0 = Vec3::ZERO;
}

fn apply_move<M: Send + Sync + 'static + Unpin>(
    event: On<Fire<Move>>,
    s_main_camera: Single<&Transform, With<MainCamera<M>>>,
    mut s_fly_cam: Single<&mut LinearVelocity, With<FlyCam<M>>>,
    fly_cam_settings: Res<FlyCamSettings>,
) {
    s_fly_cam.0 = ((s_main_camera.rotation * Vec3::new(event.value.x, 0., event.value.z))
        + event.value.y * Vec3::Y)
        * fly_cam_settings.movement_speed;
}

fn stop_move<M: Send + Sync + 'static>(_: On<Complete<Move>>, mut s_fly_cam: Single<&mut LinearVelocity, With<FlyCam<M>>>) {
    s_fly_cam.0 = Vec3::ZERO;
}

fn apply_rotate<M: Send + Sync + 'static + Unpin>(
    event: On<Fire<Rotate>>,
    fly_cam_settings: Res<FlyCamSettings>,
    mut s_fly_cam: Single<&mut Transform, With<MainCamera<M>>>,
) {
    let (mut yaw, mut pitch, _) = s_fly_cam.rotation.to_euler(EulerRot::YXZ);
    pitch -= (fly_cam_settings.sensitivity * event.value.y).to_radians();
    yaw -= (fly_cam_settings.sensitivity * event.value.x).to_radians();

    pitch = pitch.clamp(-1.54, 1.54);

    // Order is important to prevent unintended roll
    s_fly_cam.rotation =
        Quat::from_axis_angle(Vec3::Y, yaw) * Quat::from_axis_angle(Vec3::X, pitch);
}

fn trigger_rotate<M: Send + Sync + 'static>(
    mut commands: Commands,
    s_window: Single<&Window, With<PrimaryWindow>>,
    rotate_action: Single<Entity, (With<Action<Rotate>>, With<ActionOf<FlyCam<M>>>)>,
    mut mouse_motion: MessageReader<MouseMotion>,
) {
    let mut value = Vec2::ZERO;

    for mouse_motion in mouse_motion.read() {
        value += mouse_motion.delta;
    }

    if s_window.height() < s_window.width() {
        let window_scale = s_window.height() / s_window.width();
        value.y *= window_scale;
    } else {
        let window_scale = s_window.width() / s_window.height();
        value.x *= window_scale;
    }

    commands
        .entity(*rotate_action)
        .insert(ActionMock::once(TriggerState::Fired, value));
}
