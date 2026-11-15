use crate::game::GameplaySystems;
use crate::game::unit::{Armor, Health};
use crate::{AppSystems, PausableSystems};
use bevy::input::common_conditions::input_pressed;
use bevy::prelude::*;
use bevy_ui_anchor::{AnchorPoint, AnchorUiConfig, AnchorUiPlugin, AnchoredUiNodes};

pub fn plugin(app: &mut App) {
    app.add_plugins(AnchorUiPlugin::<UiCameraMarker>::new())
        .add_observer(add_health_hud)
        .add_systems(
            Update,
            (
                update_health_and_armor.in_set(AppSystems::Update),
                reset_dummy.run_if(input_pressed(KeyCode::KeyR)),
            )
                .in_set(GameplaySystems)
                .in_set(PausableSystems),
        );
}

#[derive(Component, Default, Clone, Reflect)]
#[reflect(Component)]
#[type_path = "api"]
pub struct UiCameraMarker;

#[derive(Component, Default, Clone)]
pub struct Hud;

#[derive(Component, FromTemplate)]
pub struct HudHealth(pub Entity);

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

pub fn hud_health(target: Entity) -> impl Scene {
    bsn! {
        HudHealth(target)
        Node {
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.),
            align_items: AlignItems::FlexEnd,
            justify_content: JustifyContent::Center,
        }
    }
}

pub fn hud_health_section_full() -> impl Scene {
    bsn! {
        HudHealthSectionFull
        Node {
            height: Val::Px(8.),
            width: Val::Px(40.),
            border: UiRect::all(Val::Px(1.)),
            padding: UiRect::all(Val::Px(1.)),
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
            height: Val::Px(8.),
            width: Val::Px(40.),
            border: UiRect::all(Val::Px(1.)),
            padding: UiRect::all(Val::Px(1.)),
        }
        BorderColor::from(Color::Srgba(Srgba::RED))
    }
}

pub fn hud_armor_section(resistance: u32) -> impl Scene {
    bsn! {
        HudArmorSection
        Node {
            height: Val::Px(8.),
            width: Val::Px({resistance as f32 / 2.5})
            border: UiRect::all(Val::Px(1.)),
            padding: UiRect::all(Val::Px(1.)),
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
    q_hud_health: Query<(Entity, &HudHealth)>,
    q_units: Query<(&Health, &Armor), Or<(Changed<Health>, Changed<Armor>)>>,
) {
    for (hud_entity, health, armor) in
        q_hud_health
            .iter()
            .flat_map(|(hud_entity, hud_health)| match q_units.get(hud_health.0) {
                Ok((health, armor)) => Some((hud_entity, health, armor)),
                Err(_) => None,
            })
    {
        let mut sections_full_health = Vec::new();
        let mut sections_empty_health = Vec::new();
        let mut sections_armor = Vec::new();

        for _ in 0..health.current {
            sections_full_health.push(hud_health_section_full())
        }

        for _ in 0..health.sections - health.current {
            sections_empty_health.push(hud_health_section_empty())
        }

        for section in armor.iter() {
            sections_armor.push(hud_armor_section(*section))
        }

        commands
            .entity(hud_entity)
            .despawn_children()
            .apply_scene(bsn! {
                Children [
                    {sections_full_health}
                    --
                    {sections_empty_health}
                    --
                    {sections_armor}
                ]
            });
    }
}

fn reset_dummy(mut s_hud_dummy: Single<(&mut Health, &mut Armor), With<HudDummy>>) {
    s_hud_dummy.0.current = s_hud_dummy.0.sections;
    s_hud_dummy.1.0 = vec![100, 200, 100]
}

fn add_health_hud(unit: On<Add<Health>>, mut commands: Commands) {
    let offset = Some(Vec3::new(0., 0.5, 0.));

    info!("Adding health hud to {}", unit.entity);
    commands.entity(unit.entity).apply_scene(bsn! {
        AnchoredUiNodes [
            AnchorUiConfig {
                anchorpoint: AnchorPoint::bottommid(),
                offset: offset,
            }
            @hud_health(unit.entity)
        ]
    });
}
