//! The game's menus and transitions between them.

mod credits;
mod main;
mod pause;
mod settings;
mod character_select;
mod controls;

use crate::MenuCamera;
use bevy::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.init_state::<Menu>();

    app.add_plugins((
        credits::plugin,
        main::plugin,
        settings::plugin,
        pause::plugin,
        character_select::plugin,
        controls::plugin,
    ));

    app.add_observer(link_menu_ui_to_menu_camera);
}

#[derive(Component, Default, Clone)]
pub struct MenuUi;

#[derive(States, Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum Menu {
    #[default]
    None,
    Main,
    Credits,
    Settings,
    Pause,
    CharacterSelect,
    Controls,
}

fn link_menu_ui_to_menu_camera(
    menu_ui: On<Add<MenuUi>>,
    mut commands: Commands,
    s_menu_camera: Single<Entity, With<MenuCamera>>,
) {
    commands
        .entity(menu_ui.entity)
        .insert(UiTargetCamera(*s_menu_camera));
}
