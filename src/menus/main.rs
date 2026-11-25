//! The main menu (seen on the title screen).

use bevy::prelude::*;

use crate::screens::loading::LoadingAssets;
use crate::{menus::Menu, screens::Screen, theme::widget};
use crate::menus::MenuUi;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Menu::Main), spawn_main_menu);
}

fn spawn_main_menu(mut commands: Commands) {
    #[cfg(not(target_family = "wasm"))]
    let children = bsn_list! {
        @widget::button("Play")
        on(enter_loading_or_pregame_screen)
        --
        @widget::button("Settings")
        on(open_settings_menu)
        --
        @widget::button("Credits")
        on(open_credits_menu)
        --
        @widget::button("Controls")
        on(open_controls_menu)
        --
        @widget::button("Exit")
        on(exit_app)
    };
    #[cfg(target_family = "wasm")]
    let children = bsn_list! {
        @widget::button("Play"),
        on(enter_loading_or_gameplay_screen)
        --
        @widget::button("Settings")
        on(open_settings_menu)
        --
        @widget::button("Credits")
        on(open_credits_menu)
        --
        @widget::button("Controls")
        on(open_controls_menu)
    };
    commands.spawn_scene(bsn! {
        @widget::ui_root("Main Menu")
        MenuUi
        GlobalZIndex(2)
        DespawnOnExit<Menu>(Menu::Main)
        Children [
            {children}
        ]
    });
}

fn enter_loading_or_pregame_screen(
    _: On<PointerClick>,
    loading_assets: Res<LoadingAssets>,
    mut next_screen: ResMut<NextState<Screen>>,
) {
    if loading_assets.is_all_done() {
        next_screen.set(Screen::Pregame);
    } else {
        next_screen.set(Screen::Loading);
    }
}

fn open_settings_menu(_: On<PointerClick>, mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::Settings);
}

fn open_credits_menu(_: On<PointerClick>, mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::Credits);
}

fn open_controls_menu(_: On<PointerClick>, mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::Controls);
}

#[cfg(not(target_family = "wasm"))]
fn exit_app(_: On<PointerClick>, mut app_exit: MessageWriter<AppExit>) {
    app_exit.write(AppExit::Success);
}
