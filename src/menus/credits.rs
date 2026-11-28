//! The credits menu.

use crate::screens::loading::RegisterAssets;
use crate::{audio::music, menus::Menu, theme::prelude::*};
use bevy::{input::common_conditions::input_just_pressed, prelude::*};
use bevy_asset_loader::prelude::*;
use crate::menus::MenuUi;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Menu::Credits), spawn_credits_menu);
    app.add_systems(
        Update,
        go_back.run_if(in_state(Menu::Credits).and_then(input_just_pressed(KeyCode::Escape))),
    );

    app.init_state::<CreditsAssetsLoaded>();
    app.register_assets::<CreditsAssetsLoaded>(CreditsAssetsLoaded(true));
    app.add_loading_state(
        LoadingState::new(CreditsAssetsLoaded(false))
            .load_collection::<CreditsAssets>()
            .continue_to_state(CreditsAssetsLoaded(true)),
    );
    app.add_systems(OnEnter(Menu::Credits), start_credits_music);
}

#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
struct CreditsAssetsLoaded(pub bool);

#[derive(AssetCollection, Resource)]
struct CreditsAssets {
    #[asset(path = "audio/music/Monkeys Spinning Monkeys.ogg")]
    music: Handle<AudioSource>,
}

impl FromWorld for CreditsAssets {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            music: assets.load("audio/music/Monkeys Spinning Monkeys.ogg"),
        }
    }
}

fn spawn_credits_menu(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        @widget::ui_root("Credits Menu")
        MenuUi
        GlobalZIndex(2)
        DespawnOnExit<Menu>(Menu::Credits)
        Children [
            @widget::header("Created by")
            --
            @created_by()
            --
            @widget::header("Assets")
            --
            @assets()
            --
            @widget::button("Back")
            on(go_back_on_click)
        ]
    });
}

fn created_by() -> impl Scene {
    grid(vec![
        ["Joe Shmoe", "Implemented alligator wrestling AI"],
        ["Jane Doe", "Made the music for the alien invasion"],
    ])
}

fn assets() -> impl Scene {
    grid(vec![
        ["Ducky sprite", "CC0 by Caz Creates Games"],
        ["Button SFX", "CC0 by Jaszunio15"],
        ["Music", "CC BY 3.0 by Kevin MacLeod"],
        [
            "Bevy logo",
            "All rights reserved by the Bevy Foundation, permission granted for splash screen use when unmodified",
        ],
    ])
}

fn grid(content: Vec<[&'static str; 2]>) -> impl Scene {
    let children: Vec<_> = content
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, text)| {
            bsn! {
                @widget::label(text)
                Node {
                    justify_self: {if i.is_multiple_of(2) {
                        JustifySelf::End
                    } else {
                        JustifySelf::Start
                    }}
                }
            }
        })
        .collect();
    bsn! {
        Name("Grid")
        Node {
            display: Display::Grid,
            row_gap: px(10),
            column_gap: px(30),
            grid_template_columns: {vec![RepeatedGridTrack::px(2, 400.0)]}
        }
        Children [
            {children}
        ]
    }
}

fn go_back_on_click(_: On<PointerClick>, mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::Main);
}

fn go_back(mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::Main);
}

fn start_credits_music(mut commands: Commands, credits_music: Res<CreditsAssets>) {
    commands.spawn_scene(bsn! {
        Name("Credits Music")
        DespawnOnExit<Menu>(Menu::Credits)
        @music(credits_music.music.clone())
    });
}
