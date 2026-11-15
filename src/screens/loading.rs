//! A loading screen during which game assets are loaded if necessary.
//! This reduces stuttering, especially for audio on Wasm.

use crate::{screens::Screen, theme::prelude::*};
use bevy::prelude::*;
use std::any::TypeId;
use std::collections::HashMap;

pub(super) fn plugin(app: &mut App) {
    app.init_state::<AssetsLoaded>();
    app.init_resource::<LoadingAssets>();
    app.add_systems(OnEnter(Screen::Loading), spawn_loading_screen);

    app.configure_sets(
        Update,
        AssetsLoadingSystems.run_if(resource_exists::<LoadingAssets>),
    );

    app.add_systems(
        Update,
        (
            all_resources_loaded.after(AssetsLoadingSystems),
            enter_pregame_screen
                .run_if(in_state(Screen::Loading).and_then(in_state(AssetsLoaded(true)))),
        )
            .chain(),
    );
}

pub trait RegisterAssets {
    fn register_assets<S: States>(&mut self, loaded: S) -> &mut Self;
}

impl RegisterAssets for App {
    fn register_assets<S: States>(&mut self, loaded: S) -> &mut Self {
        self.add_systems(
            Update,
            (
                register_assets_loading_state::<S>.run_if(not(in_state(loaded.clone()))),
                update_assets_loading_state::<S>.run_if(in_state(loaded)),
            )
                .in_set(AssetsLoadingSystems),
        )
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
struct AssetsLoadingSystems;

#[derive(States, Eq, PartialEq, Clone, Copy, Debug, Hash, Default)]
pub struct AssetsLoaded(pub bool);

#[derive(Resource, Default)]
pub struct LoadingAssets(HashMap<TypeId, bool>);

impl LoadingAssets {
    pub fn is_all_done(&self) -> bool {
        self.0.values().all(|&loaded| loaded)
    }
}

fn register_assets_loading_state<S: States>(mut loading_assets: ResMut<LoadingAssets>) {
    loading_assets.0.insert(TypeId::of::<S>(), false);
}

fn update_assets_loading_state<S: States>(mut loading_assets: ResMut<LoadingAssets>) {
    loading_assets.0.insert(TypeId::of::<S>(), true);
}

fn all_resources_loaded(
    loading_assets: Res<LoadingAssets>,
    mut next_assets_loading_state: ResMut<NextState<AssetsLoaded>>,
) {
    if !loading_assets.is_all_done() {
        next_assets_loading_state.set(AssetsLoaded(false));

        return;
    }

    next_assets_loading_state.set(AssetsLoaded(true));
}

fn spawn_loading_screen(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        @widget::ui_root("Loading Screen")
        DespawnOnExit<Screen>(Screen::Loading)
        Children [
            @widget::label("Loading...")
        ]
    });
}

fn enter_pregame_screen(mut next_screen: ResMut<NextState<Screen>>) {
    next_screen.set(Screen::Pregame);
}
