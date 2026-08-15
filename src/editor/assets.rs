use crate::module::Module;
use bevy::dev_tools::states::log_transitions;
use bevy::prelude::*;
use bevy_asset_loader::prelude::*;
use bevy_common_assets::ron::RonAssetPlugin;
use std::collections::HashMap;

pub fn plugin(app: &mut App) {
    app.add_plugins(RonAssetPlugin::<ModuleAssetCollections>::new(&[
        "collections.ron",
    ]))
    .init_state::<AssetState>()
    .init_resource::<SelectedCollection>()
    .add_loading_state(
        LoadingState::new(AssetState::default())
            .load_collection::<AssetMetadata>()
            .continue_to_state(AssetState::MetadataLoaded),
    )
    .add_loading_state(
        LoadingState::new(AssetState::DynamicAssetsSet)
            .load_collection::<EditorAssets>()
            .continue_to_state(AssetState::Loaded),
    )
    .add_systems(OnEnter(AssetState::MetadataLoaded), handle_metadata_loaded)
    .add_systems(
        OnEnter(AssetState::CollectionSelected),
        handle_collection_selected,
    )
    .add_systems(Update, log_transitions::<AssetState>);
}

#[derive(States, Eq, PartialEq, Clone, Hash, Debug, Default)]
pub enum AssetState {
    #[default]
    Loading,
    MetadataLoaded,
    CollectionSelected,
    DynamicAssetsSet,
    Loaded,
}

#[derive(Resource, Default)]
pub struct SelectedCollection(pub Option<String>);

#[derive(serde::Deserialize, Asset, TypePath)]
pub struct ModuleAssetCollections(pub HashMap<String, Vec<(String, Module)>>);

#[derive(AssetCollection, Resource)]
pub struct AssetMetadata {
    #[asset(path = "general.collections.ron")]
    pub collections: Handle<ModuleAssetCollections>,
}

#[derive(AssetCollection, Resource)]
pub struct EditorAssets {
    #[asset(key = "collection", collection(typed))]
    pub assets: Vec<Handle<WorldAsset>>,
}

fn handle_metadata_loaded(
    mut next_asset_state: ResMut<NextState<AssetState>>,
    mut selected_collection: ResMut<SelectedCollection>,
    asset_metadata: Res<AssetMetadata>,
    asset_collections: Res<Assets<ModuleAssetCollections>>,
) -> Result {
    let asset_path_collections = asset_collections
        .get(asset_metadata.collections.id())
        .ok_or("")?;

    let first_asset_path_collection: &String = asset_path_collections.0.keys().next().ok_or("")?;

    next_asset_state.set(AssetState::CollectionSelected);
    selected_collection.0 = Some(first_asset_path_collection.clone());
    Ok(())
}

fn handle_collection_selected(
    mut next_asset_state: ResMut<NextState<AssetState>>,
    asset_metadata: Res<AssetMetadata>,
    asset_path_collections: Res<Assets<ModuleAssetCollections>>,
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

    next_asset_state.set(AssetState::DynamicAssetsSet);

    Ok(())
}
