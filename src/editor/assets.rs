use crate::ui::FilePath;
use bevy::dev_tools::states::log_transitions;
use bevy::prelude::*;
use bevy_asset_loader::prelude::*;
use bevy_common_assets::ron::RonAssetPlugin;
use std::collections::HashMap;
use wfc::prelude::{WFCInput, WFCTile, WFCTileTransformAxis3D, WithWFCType};

pub fn plugin(app: &mut App) {
    app.add_plugins(RonAssetPlugin::<ModuleMetadataCollections>::new(&[
        "collections.ron",
    ]))
    .add_plugins(RonAssetPlugin::<
        WFCInput<UVec3, IVec3, WFCTileTransformAxis3D>,
    >::new(&["input.ron"]))
    .init_state::<ModuleAssetState>()
    .init_state::<InputAssetState>()
    .init_resource::<SelectedCollection>()
    .add_loading_state(
        LoadingState::new(ModuleAssetState::default())
            .load_collection::<ModuleMetadata>()
            .continue_to_state(ModuleAssetState::MetadataLoaded),
    )
    .add_loading_state(
        LoadingState::new(ModuleAssetState::DynamicAssetsSet)
            .load_collection::<ModuleSceneAssets>()
            .continue_to_state(ModuleAssetState::Loaded),
    )
    .add_loading_state(
        LoadingState::new(InputAssetState::DynamicAssetsSet)
            .load_collection::<InputAsset>()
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
    .add_systems(OnEnter(ModuleAssetState::Loaded), start_loading_input)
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

#[derive(States, Eq, PartialEq, Clone, Hash, Debug, Default)]
pub enum InputAssetState {
    #[default]
    Waiting,
    Loading,
    DynamicAssetsSet,
    Loaded,
}

#[derive(Resource, Default)]
pub struct SelectedCollection(pub Option<String>);

#[derive(serde::Deserialize, Asset, TypePath)]
pub struct ModuleMetadataCollections(
    pub HashMap<String, Vec<(String, WithWFCType<WFCTile<WFCTileTransformAxis3D>>)>>,
);

#[derive(AssetCollection, Resource)]
pub struct ModuleMetadata {
    #[asset(path = "general.collections.ron")]
    pub collections: Handle<ModuleMetadataCollections>,
}

#[derive(AssetCollection, Resource)]
pub struct ModuleSceneAssets {
    #[asset(key = "collection", collection(typed))]
    pub assets: Vec<Handle<WorldAsset>>,
}

#[derive(AssetCollection, Resource)]
pub struct InputAsset {
    #[asset(key = "input")]
    pub input: Handle<WFCInput<UVec3, IVec3, WFCTileTransformAxis3D>>,
}

fn start_loading_input(mut next_asset_state: ResMut<NextState<InputAssetState>>) {
    next_asset_state.set(InputAssetState::Loading);
}

fn set_dynamic_input_assets(
    file_path: Res<FilePath>,
    mut next_asset_state: ResMut<NextState<InputAssetState>>,
    mut dynamic_assets: ResMut<DynamicAssets>,
) {
    dynamic_assets.register_asset(
        "input",
        Box::new(StandardDynamicAsset::File {
            path: format!("{}.input.ron", file_path.0),
        }),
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

    let first_asset_path_collection: &String = asset_path_collections.0.keys().next().ok_or("")?;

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

    let assets = asset_path_collections
        .0
        .get(path)
        .ok_or("")?
        .iter()
        .map(|(p, _)| StandardDynamicAsset::File { path: p.clone() })
        .collect::<Vec<_>>();

    dynamic_assets.register_asset("collection", Box::new(assets));

    next_asset_state.set(ModuleAssetState::DynamicAssetsSet);

    Ok(())
}
