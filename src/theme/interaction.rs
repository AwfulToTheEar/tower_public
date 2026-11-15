use crate::screens::loading::RegisterAssets;
use crate::audio::sound_effect;
use bevy::prelude::*;
use bevy_asset_loader::prelude::*;
use crate::theme::ThemeAssetsLoaded;

pub(super) fn plugin(app: &mut App) {
    app.add_observer(apply_interaction_palette_on_click);
    app.add_observer(apply_interaction_palette_on_over);
    app.add_observer(apply_interaction_palette_on_out);
    app.add_observer(apply_interaction_palette_on_release);

    app.add_sub_state::<InteractionAssetsLoaded>();
    app.register_assets::<InteractionAssetsLoaded>(InteractionAssetsLoaded(true));
    app.add_loading_state(
        LoadingState::new(InteractionAssetsLoaded(false))
            .load_collection::<InteractionAssets>()
            .continue_to_state(InteractionAssetsLoaded(true)),
    );
    app.add_observer(play_sound_effect_on_click.run_if(in_state(InteractionAssetsLoaded(true))));
    app.add_observer(play_sound_effect_on_over.run_if(in_state(InteractionAssetsLoaded(true))));
}

#[derive(SubStates, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[source(ThemeAssetsLoaded = ThemeAssetsLoaded(true))]
struct InteractionAssetsLoaded(pub bool);

#[derive(AssetCollection, Resource)]
struct InteractionAssets {
    #[asset(path = "audio/sound_effects/button_hover.ogg")]
    hover: Handle<AudioSource>,
    #[asset(path = "audio/sound_effects/button_click.ogg")]
    click: Handle<AudioSource>,
}

/// Palette for widget interactions. Add this to an entity that supports
/// [`Interaction`]s, such as a button, to change its [`BackgroundColor`] based
/// on the current interaction state.
#[derive(Component, Debug, Reflect, Default, Clone)]
#[reflect(Component)]
pub struct InteractionPalette {
    pub none: Color,
    pub hovered: Color,
    pub pressed: Color,
}

fn apply_interaction_palette_on_click(
    click: On<PointerClick>,
    mut palette_query: Query<(&InteractionPalette, &mut BackgroundColor)>,
) {
    let Ok((palette, mut bg)) = palette_query.get_mut(click.event_target()) else {
        return;
    };

    *bg = palette.pressed.into();
}

fn apply_interaction_palette_on_release(
    click: On<PointerRelease>,
    mut palette_query: Query<(&InteractionPalette, &mut BackgroundColor)>,
) {
    let Ok((palette, mut bg)) = palette_query.get_mut(click.event_target()) else {
        return;
    };

    *bg = palette.hovered.into();
}

fn apply_interaction_palette_on_over(
    over: On<PointerOver>,
    mut palette_query: Query<(&InteractionPalette, &mut BackgroundColor)>,
) {
    let Ok((palette, mut bg)) = palette_query.get_mut(over.event_target()) else {
        return;
    };

    *bg = palette.hovered.into();
}

fn apply_interaction_palette_on_out(
    out: On<PointerOut>,
    mut palette_query: Query<(&InteractionPalette, &mut BackgroundColor)>,
) {
    let Ok((palette, mut bg)) = palette_query.get_mut(out.event_target()) else {
        return;
    };

    *bg = palette.none.into();
}

fn play_sound_effect_on_click(
    on: On<PointerClick>,
    interaction_assets: Res<InteractionAssets>,
    interaction_entities: Query<Entity, With<InteractionPalette>>,
    mut commands: Commands,
) {
    if interaction_entities.contains(on.event_target()) {
        commands.spawn_scene(sound_effect(interaction_assets.click.clone()));
    }
}

fn play_sound_effect_on_over(
    on: On<PointerOver>,
    interaction_assets: Res<InteractionAssets>,
    interaction_entities: Query<Entity, With<InteractionPalette>>,
    mut commands: Commands,
) {
    if interaction_entities.contains(on.event_target()) {
        commands.spawn_scene(sound_effect(interaction_assets.hover.clone()));
    }
}
