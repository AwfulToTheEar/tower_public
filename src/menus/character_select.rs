use crate::game::player::{Player, WeaponAttachmentPoint};
use crate::menus::{Menu, MenuUi};
use crate::pregame::{grenade, hacker, heavy, ronin, weapon_fast, weapon_medium, weapon_slow};
use crate::screens::Screen;
use crate::theme::widget;
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.init_resource::<CharacterBuilder>()
        .add_observer(apply_player_builder)
        .add_systems(OnEnter(Menu::CharacterSelect), character_select.spawn());
}

#[derive(Resource, Default)]
pub struct CharacterBuilder {
    base: Option<fn() -> Box<dyn Scene>>,
    weapon: Option<fn(Entity) -> Box<dyn Scene>>,
}

#[derive(Component, Default, Clone)]
struct CharacterSettings;

fn character_select() -> impl Scene {
    bsn! {
        @widget::ui_root("Character Select")
        Node {
            align_items: AlignItems::Start,
            justify_content: JustifyContent::Start,
            padding: px(20),
        }
        MenuUi
        DespawnOnExit<Menu>(Menu::CharacterSelect)
        Children [
            Node {
                display: Display::Flex,
                width: percent(100.),
                column_gap: px(20),
            }
            Children [
                @widget::button("Hacker")
                on(select_character_hacker)
                --
                @widget::button("Ronin")
                on(select_character_ronin)
                --
                @widget::button("Heavy")
                on(select_character_heavy)
            ]
            --
            @widget::header("Settings")
            CharacterSettings
            Node {
                display: Display::Flex,
                height: percent(100.),
                width: percent(100.),
                flex_direction: FlexDirection::Column,
                row_gap: px(20),
            }
            --
            @widget::button("Enter Gameplay")
            on(enter_gameplay)
        ]
    }
}

fn apply_player_builder(
    player: On<Add<Player>>,
    mut commands: Commands,
    character_builder: Res<CharacterBuilder>,
    children: Query<&Children>,
    q_weapon_attachment_points: Query<Entity, With<WeaponAttachmentPoint>>,
) {
    for entity in q_weapon_attachment_points.iter().filter(|entity| {
        children
            .iter_descendants(player.entity)
            .any(|decendent| decendent == *entity)
    }) {
        commands.entity(entity).apply_scene(bsn! {
            Children [
                @{character_builder.weapon.unwrap()(player.entity)}
            ]
        });
    }

    commands
        .entity(player.entity)
        .apply_scene(character_builder.base.unwrap()());
}

fn enter_gameplay(_: On<PointerClick>, mut next_screen: ResMut<NextState<Screen>>) {
    next_screen.set(Screen::Gameplay);
}

fn select_character_hacker(
    _: On<PointerClick>,
    mut commands: Commands,
    mut character_builder: ResMut<CharacterBuilder>,
    s_character_settings: Single<Entity, With<CharacterSettings>>,
) {
    character_builder.base = Some(hacker);

    commands
        .entity(*s_character_settings)
        .despawn_children()
        .apply_scene(character_settings_hacker());
}

fn select_character_ronin(
    _: On<PointerClick>,
    mut commands: Commands,
    mut character_builder: ResMut<CharacterBuilder>,
    s_character_settings: Single<Entity, With<CharacterSettings>>,
) {
    character_builder.base = Some(ronin);

    commands
        .entity(*s_character_settings)
        .despawn_children()
        .apply_scene(character_settings_ronin());
}

fn select_character_heavy(
    _: On<PointerClick>,
    mut commands: Commands,
    mut character_builder: ResMut<CharacterBuilder>,
    s_character_settings: Single<Entity, With<CharacterSettings>>,
) {
    character_builder.base = Some(heavy);

    commands
        .entity(*s_character_settings)
        .despawn_children()
        .apply_scene(character_settings_heavy());
}

fn select_fast_weapon(_: On<PointerClick>, mut character_builder: ResMut<CharacterBuilder>) {
    character_builder.weapon = Some(weapon_fast);
}

fn select_medium_weapon(_: On<PointerClick>, mut character_builder: ResMut<CharacterBuilder>) {
    character_builder.weapon = Some(weapon_medium);
}

fn select_slow_weapon(_: On<PointerClick>, mut character_builder: ResMut<CharacterBuilder>) {
    character_builder.weapon = Some(weapon_slow);
}

fn select_grenade(_: On<PointerClick>, mut character_builder: ResMut<CharacterBuilder>) {
    character_builder.weapon = Some(grenade);
}

fn character_settings_hacker() -> impl Scene {
    bsn! {
        Children [
            @widget::button("Fast Weapon")
            on(select_fast_weapon)
            --
            @widget::button("Grenade")
            on(select_grenade)
        ]
    }
}
fn character_settings_ronin() -> impl Scene {
    bsn! {
        Children [
            @widget::button("Fast Weapon")
            on(select_fast_weapon)
            --
            @widget::button("Medium Weapon")
            on(select_medium_weapon)
        ]
    }
}
fn character_settings_heavy() -> impl Scene {
    bsn! {
        Children [
            @widget::button("Slow Weapon")
            on(select_slow_weapon)
        ]
    }
}
