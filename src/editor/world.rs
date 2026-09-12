use crate::general_controls::GeneralControls;
use crate::ui::camera_view::CameraViewMarker;
use avian3d::prelude::*;
use bevy::camera::visibility::{Layer, RenderLayers};
use bevy::camera::{CameraOutputMode, RenderTarget};
use bevy::dev_tools::infinite_grid::{InfiniteGrid, InfiniteGridPlugin, InfiniteGridSettings};
use bevy::feathers::palette::{X_AXIS, Y_AXIS, Z_AXIS};
use bevy::prelude::*;
use bevy::render::render_resource::{
    BlendState, Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
};
use bevy_enhanced_input::prelude::*;
use bevy_inspector_egui::bevy_egui::{
    EguiGlobalSettings, EguiTextureHandle, EguiUserTextures, PrimaryEguiContext,
};
use enum_iterator::Sequence;
use std::marker::PhantomData;
use crate::ui::wfc_output_view::WFCOutputViewMarker;

pub fn plugin(app: &mut App) {
    app.add_plugins(InfiniteGridPlugin)
        .init_state::<GroundPlain>()
        .add_observer(on_add_main_camera::<CameraViewMarker>)
        .add_observer(on_add_main_camera::<WFCOutputViewMarker>)
        .add_observer(set_main_camera_render_layers::<CameraViewMarker>)
        .add_observer(set_main_camera_render_layers::<WFCOutputViewMarker>)
        .add_systems(Startup, (world.spawn(), disable_equi_auto_create))
        .add_systems(
            Update,
            update_infinite_grid_rotation.run_if(state_changed::<GroundPlain>),
        );
}

pub trait WithRenderLayer {
    const RENDER_LAYER: Layer;
}

#[derive(SceneComponent, Default, Clone, FromTemplate)]
#[scene(MainCameraProps)]
pub struct MainCamera<M: Send + Sync + 'static + Unpin> {
    phantom: PhantomData<M>,
    pub target: Handle<Image>,
}

#[derive(Default)]
pub struct MainCameraProps {
    pub(crate) size: UVec2,
}

impl<M: Send + Sync + 'static + Unpin> MainCamera<M> {
    fn scene(props: MainCameraProps) -> impl Scene {
        let size = Extent3d {
            width: props.size.x,
            height: props.size.y,
            ..default()
        };

        // This is the texture that will be rendered to.
        let mut image = Image {
            texture_descriptor: TextureDescriptor {
                label: None,
                size,
                dimension: TextureDimension::D2,
                format: TextureFormat::Bgra8UnormSrgb,
                mip_level_count: 1,
                sample_count: 1,
                usage: TextureUsages::TEXTURE_BINDING
                    | TextureUsages::COPY_DST
                    | TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            },
            ..default()
        };

        image.resize(size);

        bsn! {
            Name("MainCamera")
            MainCamera<M> {
                target: asset_value(image)
            }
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
        @GeneralControls<CameraViewMarker> {
            @camera_transform: camera_transform
        },
        @GeneralControls<WFCOutputViewMarker> {
            @camera_transform: camera_transform
        }
    }
}

fn on_add_main_camera<M: Send + Sync + 'static + Unpin>(
    _: On<Add, MainCamera<M>>,
    mut commands: Commands,
    mut egui_user_textures: ResMut<EguiUserTextures>,
    s_main_camera: Single<(Entity, &MainCamera<M>)>,
) {
    let (entity, main_camera) = s_main_camera.into_inner();

    egui_user_textures.add_image(EguiTextureHandle::Strong(main_camera.target.clone()));

    commands
        .entity(entity)
        .insert(RenderTarget::Image(main_camera.target.clone().into()));
}

fn disable_equi_auto_create(mut egui_global_settings: ResMut<EguiGlobalSettings>) {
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

fn set_main_camera_render_layers<M: WithRenderLayer + Send + Sync + 'static + Unpin>(
    event: On<Add, MainCamera<M>>,
    mut commands: Commands,
) {
    commands
        .entity(event.entity)
        .insert(RenderLayers::default().with(M::RENDER_LAYER));
}
