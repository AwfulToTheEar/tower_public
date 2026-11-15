//! Reusable UI widgets & theming.

// Unused utilities may trigger this lints undesirably.
#![allow(dead_code)]

pub mod interaction;
pub mod palette;
pub mod widget;

#[allow(unused_imports)]
pub mod prelude {
    pub use super::{interaction::InteractionPalette, palette as ui_palette, widget};
}

use bevy::prelude::*;
use bevy_asset_loader::prelude::*;
use crate::screens::loading::RegisterAssets;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(interaction::plugin);
    app.init_state::<ThemeAssetsLoaded>();
    app.register_assets::<ThemeAssetsLoaded>(ThemeAssetsLoaded(true));
    app.add_loading_state(
        LoadingState::new(ThemeAssetsLoaded(false))
            .load_collection::<ThemeAssets>()
            .continue_to_state(ThemeAssetsLoaded(true)),
    );
}
#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
struct ThemeAssetsLoaded(pub bool);

#[derive(AssetCollection, Resource)]
struct ThemeAssets {
    #[asset(path = "images/WiddershinsTitle.png")]
    pub title: Handle<Image>,
    #[asset(path = "fonts/BlackOpsOne-Regular.ttf")]
    pub main_font: Handle<Font>,
    #[asset(path = "images/Border9Sprite.png")]
    pub button_bg: Handle<Image>,
}

impl ThemeAssets {
    const BUTTON_BG_SLICER: TextureSlicer = TextureSlicer {
        border: BorderRect::axes(65., 68.),
        center_scale_mode: SliceScaleMode::Stretch,
        sides_scale_mode: SliceScaleMode::Stretch,
        max_corner_scale: 1.0,
    };
}
