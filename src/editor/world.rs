use crate::flycam::FlyCam;
use crate::general_controls::GeneralControls;
use avian3d::prelude::*;
use bevy::camera::CameraOutputMode;
use bevy::camera::visibility::RenderLayers;
use bevy::dev_tools::infinite_grid::{InfiniteGrid, InfiniteGridPlugin, InfiniteGridSettings};
use bevy::feathers::palette::{X_AXIS, Y_AXIS, Z_AXIS};
use bevy::prelude::*;
use bevy::render::render_resource::BlendState;
use bevy_enhanced_input::prelude::*;
use bevy_inspector_egui::bevy_egui::{EguiGlobalSettings, PrimaryEguiContext};
use enum_iterator::Sequence;

pub fn plugin(app: &mut App) {
    app.add_plugins(InfiniteGridPlugin)
        .init_state::<GroundPlain>()
        .add_systems(Startup, (world.spawn(), disable_equi_auto_create))
        .add_systems(
            Update,
            update_infinite_grid_rotation.run_if(state_changed::<GroundPlain>),
        );
}

#[derive(SceneComponent, Default, Clone)]
pub struct MainCamera;

impl MainCamera {
    fn scene() -> impl Scene {
        bsn! {
            Name("MainCamera")
            Camera3d
        }
    }
}

#[derive(States, Eq, PartialEq, Hash, Default, Clone, Copy, Debug, Sequence)]
pub enum GroundPlain {
    ZY,
    #[default]
    ZX,
    YX,
}

impl GroundPlain {
    pub fn normal(&self) -> Vec3 {
        match self {
            GroundPlain::ZY => -Vec3::X,
            GroundPlain::ZX => Vec3::Y,
            GroundPlain::YX => -Vec3::Z,
        }
    }

    pub fn right(&self) -> Vec3 {
        match self {
            GroundPlain::ZY => -Vec3::Y,
            GroundPlain::ZX => -Vec3::X,
            GroundPlain::YX => -Vec3::X,
        }
    }

    pub fn forward(&self) -> Vec3 {
        match self {
            GroundPlain::ZY => Vec3::Z,
            GroundPlain::ZX => Vec3::Z,
            GroundPlain::YX => Vec3::Y,
        }
    }

    pub fn colors(&self) -> (Color, Color) {
        match self {
            GroundPlain::ZY => (Z_AXIS, Y_AXIS),
            GroundPlain::ZX => (Z_AXIS, X_AXIS),
            GroundPlain::YX => (Y_AXIS, X_AXIS),
        }
    }
}

impl From<Vec3> for GroundPlain {
    fn from(value: Vec3) -> Self {
        match value {
            Vec3::X | Vec3::NEG_X => GroundPlain::ZY,
            Vec3::Y | Vec3::NEG_Y => GroundPlain::ZX,
            Vec3::Z | Vec3::NEG_Z => GroundPlain::YX,
            _ => GroundPlain::ZX,
        }
    }
}

fn world() -> impl SceneList {
    let camera_transform = Transform::from_xyz(-10., 10., -10.).looking_at(Vec3::ZERO, Vec3::Y);
    bsn_list! {
        Name("World")
        Transform
        Visibility
        Children [
            Name("Ground")
            InfiniteGrid,
        ],
        Name("Ui Camera")
        Camera2d
        PrimaryEguiContext
        RenderLayers::none()
        Camera {
            order: 1,
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            clear_color: ClearColorConfig::Custom(Color::NONE),
        },
        Name("General Controls")
        GeneralControls
        template_value(RigidBody::Kinematic)
        LinearVelocity(Vec3::ZERO)
        Visibility
        Transform {
            translation: {camera_transform.translation},
        }
        Children [
            Transform {
                rotation: {camera_transform.rotation},
            }
            @MainCamera
        ]
    }
}

fn disable_equi_auto_create(    mut egui_global_settings: ResMut<EguiGlobalSettings>,) {
    egui_global_settings.auto_create_primary_context = false;
}

fn update_infinite_grid_rotation(
    ground_plain: Res<State<GroundPlain>>,
    mut s_infinite_grid: Single<(&mut Transform, &mut InfiniteGridSettings), With<InfiniteGrid>>,
) {
    let (mut transform, mut settings) = s_infinite_grid.into_inner();

    transform.look_at(ground_plain.forward(), ground_plain.normal());

    let (forward, right) = ground_plain.colors();

    settings.z_axis_color = forward;
    settings.x_axis_color = right;
}
