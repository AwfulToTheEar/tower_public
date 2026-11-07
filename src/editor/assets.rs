use std::collections::HashSet;
use crate::ui::InputFilePath;
use bevy::asset::AssetPath;
use bevy::dev_tools::states::log_transitions;
use bevy::log::tracing_subscriber::util::SubscriberInitExt;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy_asset_loader::prelude::*;
use bevy_common_assets::ron::RonAssetPlugin;
use glob::glob;
use std::path::{Path, PathBuf};
use bevy_ghx_proc_gen::proc_gen::generator::model::Model;
use bevy_ghx_proc_gen::proc_gen::generator::socket::SocketsCartesian3D;
use bevy_ghx_proc_gen::proc_gen::ghx_grid::cartesian::coordinates::Cartesian3D;
use wfc::prelude::{WFCInput, WFCTile, WFCTileTransformAxis3D, WFCTileType, WithWFCType};
use crate::EditorTileType;

pub fn plugin(app: &mut App) {
    app.add_plugins(RonAssetPlugin::<ModuleMetadataCollections>::new(&[
        "collections.ron",
    ]))
    .add_plugins(RonAssetPlugin::<
        WFCInput<UVec3, IVec3, WFCTileTransformAxis3D, EditorTileType>,
    >::new(&["input.ron"]))
    .init_state::<ModuleAssetState>()
    .add_sub_state::<InputAssetState>()
    .init_resource::<SelectedCollection>()
    .add_loading_state(
        LoadingState::new(ModuleAssetState::default())
            .load_collection::<ModuleMetadata>()
            .continue_to_state(ModuleAssetState::MetadataLoaded),
    )
    .add_loading_state(
        LoadingState::new(ModuleAssetState::DynamicAssetsSet)
            .load_collection::<ModuleSceneHandles>()
            .continue_to_state(ModuleAssetState::Loaded),
    )
    .add_loading_state(
        LoadingState::new(InputAssetState::DynamicAssetsSet)
            .load_collection::<InputHandles>()
            .continue_to_state(InputAssetState::Loaded),
    )
    .add_systems(OnEnter(InputAssetState::Loading), set_dynamic_input_assets)
    .add_systems(
        OnEnter(ModuleAssetState::MetadataLoaded),
        handle_metadata_loaded,
    )
    .add_systems(
        OnEnter(ModuleAssetState::CollectionSelected),
        handle_collection_selected,
    )
    .add_systems(Update, log_transitions::<ModuleAssetState>);
}

#[derive(States, Eq, PartialEq, Clone, Hash, Debug, Default)]
pub enum ModuleAssetState {
    #[default]
    Loading,
    MetadataLoaded,
    CollectionSelected,
    DynamicAssetsSet,
    Loaded,
}

#[derive(SubStates, Eq, PartialEq, Clone, Hash, Debug, Default)]
#[source(ModuleAssetState = ModuleAssetState::Loaded)]
pub enum InputAssetState {
    #[default]
    Loading,
    DynamicAssetsSet,
    Loaded,
}

pub type CollectionId = String;
pub type MetadataAssetPath = String;

#[derive(Eq, PartialEq, Hash, Deref, DerefMut, Debug)]
pub struct FullPath(pub String);

impl MapKey for FullPath {
    fn from_asset_path(path: &AssetPath) -> Self {
        Self(path.to_string())
    }
}

#[derive(Resource, Default, Deref, DerefMut)]
pub struct SelectedCollection(pub Option<CollectionId>);

#[derive(serde::Deserialize, Asset, TypePath, Deref, DerefMut)]
pub struct ModuleMetadataCollections(
    pub HashMap<CollectionId, Vec<(MetadataAssetPath, Model<Cartesian3D>)>>,
);

#[derive(AssetCollection, Resource)]
pub struct ModuleMetadata {
    #[asset(path = "general.collections.ron")]
    pub collections: Handle<ModuleMetadataCollections>,
}

#[derive(AssetCollection, Resource)]
pub struct ModuleSceneHandles {
    #[asset(key = "collection", collection(typed, mapped))]
    pub handles: HashMap<FullPath, Handle<WorldAsset>>,
}

#[derive(Eq, PartialEq, Hash, Default, Reflect, Clone, Debug)]
pub struct InputPath {
    path: AssetPath<'static>,
    file_name: String
}

impl InputPath {
    pub fn full_path(&self) -> PathBuf {
        Path::new("assets").join(self.path_with_file_name_and_extension())
    }
    pub fn path(&self) -> AssetPath {
        AssetPath::from_path_buf(self.path_with_file_name_and_extension())
    }
    
    pub fn path_without_extension(&self) -> AssetPath {
        AssetPath::from_path_buf(self.path_with_file_name())
    }

    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    fn path_with_file_name_and_extension(&self) -> PathBuf {
        self.path.path().join(format!("{}.input.ron", self.file_name))
    }

    fn path_with_file_name(&self) -> PathBuf {
        self.path.path().join(self.file_name.clone())
    }
}

impl TryFrom<PathBuf> for InputPath {
    type Error = BevyError;

    fn try_from(path: PathBuf) -> Result<Self> {
        let mut path_iter = path.into_iter();
        path_iter.next();
        Self::try_from(AssetPath::from(path_iter.as_path().to_path_buf()))
    }
}

impl TryFrom<AssetPath<'_>> for InputPath {
    type Error = BevyError;
    fn try_from(path: AssetPath) -> Result<Self> {
        let mut path = path.path().to_path_buf();
        let file_name = path
            .iter()
            .last().ok_or("path empty")?
            .to_str().ok_or("path not valid utf8")?
            .split(".")
            .next().unwrap_or_else(|| unreachable!()).to_string();
        path.pop();
        Ok(Self{
            path: AssetPath::from_path_buf(path),
            file_name
        })
    }
}

impl MapKey for InputPath {
    fn from_asset_path(path: &AssetPath) -> Self {
        Self::try_from(path.clone()).unwrap_or_else(|err| {
            warn!("Could not convert path to InputPath: {:?}, {}", path, err);
            InputPath::default()
        })
    }
}

#[derive(AssetCollection, Resource, Deref)]
pub struct InputHandles {
    #[asset(key = "input_collection", collection(typed, mapped))]
    pub input_collection:
        HashMap<InputPath, Handle<WFCInput<UVec3, IVec3, WFCTileTransformAxis3D, EditorTileType>>>,
}

fn set_dynamic_input_assets(
    mut next_asset_state: ResMut<NextState<InputAssetState>>,
    mut dynamic_assets: ResMut<DynamicAssets>,
) {
    let Ok(paths) = glob("assets/**/*.input.ron") else {
        return;
    };

    let paths = paths
        .flat_map(|result| match result {
            Ok(path) => Some(InputPath::try_from(path).ok()?.path().to_string()),
            Err(err) => {
                None
            }
        })
        .collect::<Vec<_>>();
    
    dynamic_assets.register_asset(
        "input_collection",
        Box::new(StandardDynamicAsset::Files { paths }),
    );
    next_asset_state.set(InputAssetState::DynamicAssetsSet);
}

fn handle_metadata_loaded(
    mut next_asset_state: ResMut<NextState<ModuleAssetState>>,
    mut selected_collection: ResMut<SelectedCollection>,
    asset_metadata: Res<ModuleMetadata>,
    asset_collections: Res<Assets<ModuleMetadataCollections>>,
) -> Result {
    let asset_path_collections = asset_collections
        .get(asset_metadata.collections.id())
        .ok_or("")?;

    let first_asset_path_collection: &CollectionId = asset_path_collections.keys().next().ok_or("")?;

    next_asset_state.set(ModuleAssetState::CollectionSelected);
    selected_collection.0 = Some(first_asset_path_collection.clone());
    Ok(())
}

fn handle_collection_selected(
    mut next_asset_state: ResMut<NextState<ModuleAssetState>>,
    asset_metadata: Res<ModuleMetadata>,
    asset_path_collections: Res<Assets<ModuleMetadataCollections>>,
    selected_collection: Res<SelectedCollection>,
    mut dynamic_assets: ResMut<DynamicAssets>,
) -> Result {
    let Some(path) = selected_collection.0.as_ref() else {
        return Err("".into());
    };

    let asset_path_collections = asset_path_collections
        .get(asset_metadata.collections.id())
        .ok_or("")?;

    let paths = asset_path_collections
        .get(path)
        .ok_or("")?
        .iter()
        .map(|(p, _)|  p.clone())
        .collect::<Vec<_>>();

    dynamic_assets.register_asset("collection", Box::new(StandardDynamicAsset::Files {paths}));

    next_asset_state.set(ModuleAssetState::DynamicAssetsSet);

    Ok(())
}
