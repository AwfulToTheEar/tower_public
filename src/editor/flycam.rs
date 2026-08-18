use crate::world::MainCamera;
use avian3d::prelude::LinearVelocity;
use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use bevy_enhanced_input::prelude::*;
use crate::ui::EguiPointer;

pub fn plugin(app: &mut App) {
    app.add_input_context::<FlyCam>()
        .init_resource::<FlyCamSettings>()
        .add_observer(add_fly_cam_controls)
        .add_observer(remove_fly_cam_controls)
        .add_observer(apply_move)
        .add_observer(stop_move)
        .add_observer(apply_rotate)
        .add_systems(Update, (trigger_rotate, toggle_cursor, reset_velocity));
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
pub struct FlyCam;

#[derive(InputAction)]
#[action_output(Vec3)]
struct Move;

#[derive(InputAction)]
#[action_output(Vec2)]
struct Rotate;

fn add_fly_cam_controls(event: On<Add, FlyCam>, mut commands: Commands) {
    commands.entity(event.entity).insert(actions!(
        FlyCam[(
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

fn remove_fly_cam_controls(event: On<Remove, FlyCam>, mut commands: Commands) {
    commands.entity(event.entity).despawn_related::<Actions<FlyCam>>();
}

fn toggle_cursor(
    s_fly_cam_activity: Single<&ContextActivity<FlyCam>, Changed<ContextActivity<FlyCam>>>,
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

fn reset_velocity(
    s_fly_cam: Single<
        (&mut LinearVelocity, &ContextActivity<FlyCam>),
        Changed<ContextActivity<FlyCam>>,
    >,
) {
    let (mut velocity, activity) = s_fly_cam.into_inner();

    if !**activity {
        return;
    }

    velocity.0 = Vec3::ZERO;
}

fn apply_move(
    event: On<Fire<Move>>,
    s_main_camera: Single<&Transform, With<MainCamera>>,
    mut s_fly_cam: Single<&mut LinearVelocity, With<FlyCam>>,
    fly_cam_settings: Res<FlyCamSettings>,
) {
    s_fly_cam.0 = ((s_main_camera.rotation * Vec3::new(event.value.x, 0., event.value.z))
        + event.value.y * Vec3::Y)
        * fly_cam_settings.movement_speed;
}

fn stop_move(_: On<Complete<Move>>, mut s_fly_cam: Single<&mut LinearVelocity, With<FlyCam>>) {
    s_fly_cam.0 = Vec3::ZERO;
}

fn apply_rotate(
    event: On<Fire<Rotate>>,
    fly_cam_settings: Res<FlyCamSettings>,
    mut s_fly_cam: Single<&mut Transform, With<MainCamera>>,
) {
    let (mut yaw, mut pitch, _) = s_fly_cam.rotation.to_euler(EulerRot::YXZ);
    pitch -= (fly_cam_settings.sensitivity * event.value.y).to_radians();
    yaw -= (fly_cam_settings.sensitivity * event.value.x).to_radians();

    pitch = pitch.clamp(-1.54, 1.54);

    // Order is important to prevent unintended roll
    s_fly_cam.rotation =
        Quat::from_axis_angle(Vec3::Y, yaw) * Quat::from_axis_angle(Vec3::X, pitch);
}

fn trigger_rotate(
    mut commands: Commands,
    egui_pointer: Res<EguiPointer>,
    s_window: Single<&Window, With<PrimaryWindow>>,
    rotate_action: Single<Entity, With<Action<Rotate>>>,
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
