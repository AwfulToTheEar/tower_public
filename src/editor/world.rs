use crate::flycam::FlyCam;
use crate::general_controls::GeneralControls;
use avian3d::prelude::*;
use bevy::dev_tools::infinite_grid::{InfiniteGrid, InfiniteGridPlugin};
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_plugins(InfiniteGridPlugin)
        .add_systems(Startup, world.spawn());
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

fn world() -> impl SceneList {
    let camera_transform = Transform::from_xyz(10., 10., 10.).looking_at(Vec3::ZERO, Vec3::Y);
    bsn_list! {
        Name("World")
        Transform
        Visibility
        Children [
            Name("Ground")
            InfiniteGrid,
        ],
        Transform {
            translation: {camera_transform.translation},
        }
        Name("General Controls")
        @GeneralControls
        template_value(RigidBody::Kinematic)
        LinearVelocity(Vec3::ZERO)
        Children [
            Transform {
                rotation: {camera_transform.rotation},
            }
            @MainCamera
        ]
    }
}
