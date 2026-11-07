use crate::assets::{FullPath, ModuleAssetState, ModuleMetadata, ModuleMetadataCollections, ModuleSceneHandles, SelectedCollection};
use bevy::camera::RenderTarget;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
};
use bevy_ghx_proc_gen::bevy_ghx_grid::ghx_grid::cartesian::coordinates::Cartesian3D;
use bevy_ghx_proc_gen::proc_gen::generator::model::Model;
use bevy_ghx_proc_gen::proc_gen::generator::socket::{SocketsCartesian3D};
use bevy_inspector_egui::bevy_egui::{EguiTextureHandle, EguiUserTextures};
use wfc::prelude::{WFCTile, WFCTileTransformAxis3D, WithWFCType};
use crate::EditorTileType;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(ModuleAssetState::Loaded), spawn_previews)
        .add_observer(shrink_preview_to_cell);
}

#[derive(Component, Clone)]
pub struct Preview {
    pub image: Handle<Image>,
    pub scene: Handle<WorldAsset>,
    pub model: Model<Cartesian3D>,
}

#[derive(Component, Reflect)]
#[reflect(Component)]
#[type_path = "editor"]
pub struct PreviewSize(f32);

#[derive(Component, Clone, Default)]
pub struct SelectedBuildPreview;

#[derive(Component, Clone, Default)]
pub struct SelectedSelectPreview;

fn spawn_previews(
    mut commands: Commands,
    metadata: Res<ModuleMetadata>,
    selected_collection: Res<SelectedCollection>,
    editor_handles: Res<ModuleSceneHandles>,
    asset_collections: Res<Assets<ModuleMetadataCollections>>,
    mut images: ResMut<Assets<Image>>,
    mut egui_user_textures: ResMut<EguiUserTextures>,
) {
    let size = Extent3d {
        width: 512,
        height: 512,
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

    // fill image.data with zeroes
    image.resize(size);

    let selected_collection = selected_collection.0.as_ref().unwrap();

    let Some(collections) = asset_collections
        .get(metadata.collections.id())
        .map(|collections| collections.get(selected_collection).unwrap())
    else {
        return;
    };
    
    for (index, (path, model)) in collections.iter().enumerate() {
        let image_handle = images.add(image.clone());
        egui_user_textures.add_image(EguiTextureHandle::Strong(image_handle.clone()));

        let Some(handle) = editor_handles.handles.get(&FullPath(path.clone())) else {
            continue;
        };

        let layer = RenderLayers::from_layers(&[10 + index]);
        let camera_transform =
            Transform::from_translation(Vec3::new(0., 2., -2.)).looking_at(Vec3::ZERO, Vec3::Y);

        let preview = Preview {
            image: image_handle.clone(),
            scene: handle.clone(),
            model: model.clone()
        };

        commands
            .spawn_scene(bsn! {
                Name("Preview")
                Transform
                Visibility
                Children [
                    Name("Scene")
                    WorldAssetRoot({handle.clone()})
                    Transform
                    Visibility
                    template_value(layer.clone()),
                    PointLight
                    Transform {
                        translation: Vec3 {
                            y: 10.
                        }
                    }
                    template_value(layer.clone())
                ]
            })
            .insert(preview)
            .with_children(|parent| {
                parent.spawn((
                    Camera3d::default(),
                    Camera {
                        order: -1,
                        clear_color: ClearColorConfig::Custom(Color::BLACK),
                        ..default()
                    },
                    camera_transform,
                    layer,
                    RenderTarget::Image(image_handle.into()),
                ));
            });
    }
}

fn shrink_preview_to_cell(
    event: On<Add, PreviewSize>,
    mut q_previews: Query<(&mut Transform, &PreviewSize)>,
) {
    let Ok((mut transform, size)) = q_previews.get_mut(event.entity) else {
        return;
    };

    transform.scale = Vec3::ONE / size.0;
}
