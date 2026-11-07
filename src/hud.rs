use crate::AppSystems;
use crate::unit::{Armor, Health};
use bevy::input::common_conditions::input_pressed;
use bevy::prelude::*;
use bevy::text::TextEdit::Up;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, hud.spawn())
        .add_systems(Update, update_health_and_armor.in_set(AppSystems::Update))
        .add_systems(Update, reset_dummy.run_if(input_pressed(KeyCode::KeyR)));
}

#[derive(Component, Default, Clone)]
pub struct Hud;

#[derive(Component, Default, Clone)]
pub struct HudHealth;

#[derive(Component, Default, Clone)]
pub struct HudHealthSectionFull;

#[derive(Component, Default, Clone)]
pub struct HudHealthSectionEmpty;

#[derive(Component, Default, Clone)]
pub struct HudArmorSection;

#[derive(Component, Default, Clone)]
pub struct HudArmorSectionInner;

#[derive(Component, Default, Clone, Reflect)]
#[reflect(Component)]
#[type_path = "api"]
pub struct HudDummy;

pub fn hud() -> impl Scene {
    bsn! {
        #Hud
        Hud
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            padding: UiRect::all(Val::Px(10.)),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
        }
        Children [
            HudHealth
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(10.),
                align_items: AlignItems::FlexEnd,
                justify_content: JustifyContent::Center,
            }
        ]
    }
}

pub fn hud_health_section_full() -> impl Scene {
    bsn! {
        HudHealthSectionFull
        Node {
            height: Val::Px(40.),
            width: Val::Px(200.),
            border: UiRect::all(Val::Px(5.)),
            padding: UiRect::all(Val::Px(5.)),
        }
        BorderColor::from(Color::Srgba(Srgba::RED))
        Children [
            HudArmorSectionInner
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
            }
            BackgroundColor::from(Color::Srgba(Srgba::RED))
        ]
    }
}

pub fn hud_health_section_empty() -> impl Scene {
    bsn! {
        HudHealthSectionEmpty
         Node {
            height: Val::Px(40.),
            width: Val::Px(200.)
            border: UiRect::all(Val::Px(5.)),
            padding: UiRect::all(Val::Px(5.)),
        }
        BorderColor::from(Color::Srgba(Srgba::RED))
    }
}

pub fn hud_armor_section(resistance: u32) -> impl Scene {
    bsn! {
        HudArmorSection
        Node {
            height: Val::Px(40.),
            width: Val::Px({resistance as f32 * 2.})
            border: UiRect::all(Val::Px(5.)),
            padding: UiRect::all(Val::Px(5.)),
        }
        BorderColor::from(Color::Srgba(Srgba::BLUE))
        Children [
            HudArmorSectionInner
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
            }
            BackgroundColor::from(Color::Srgba(Srgba::BLUE))
        ]
    }
}

fn update_health_and_armor(
    mut commands: Commands,
    s_hud_dummy: Single<(&Health, &Armor), With<HudDummy>>,
    s_hud_health: Single<Entity, With<HudHealth>>,
) {
    let mut sections_full_health = Vec::new();
    let mut sections_empty_health = Vec::new();
    let mut sections_armor = Vec::new();

    for _ in 0..s_hud_dummy.0.current {
        sections_full_health.push(hud_health_section_full())
    }

    for _ in 0..s_hud_dummy.0.sections - s_hud_dummy.0.current {
        sections_empty_health.push(hud_health_section_empty())
    }

    for section in s_hud_dummy.1.iter() {
        sections_armor.push(hud_armor_section(*section))
    }

    commands
        .entity(s_hud_health.entity())
        .despawn_children()
        .apply_scene(bsn! {
            Children [
                {sections_full_health},
                {sections_empty_health},
                {sections_armor}
            ]
        });
}

fn reset_dummy(mut s_hud_dummy: Single<(&mut Health, &mut Armor), With<HudDummy>>) {
    s_hud_dummy.0.current = s_hud_dummy.0.sections;
    s_hud_dummy.1.0 = vec![100, 200, 100]
}
