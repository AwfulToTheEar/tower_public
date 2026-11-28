use crate::game::GameplaySystems;
use crate::game::unit::{Armor, Health};
use crate::{AppSystems, PausableSystems};
use bevy::input::common_conditions::input_pressed;
use bevy::prelude::*;
use bevy_ui_anchor::{AnchorPoint, AnchorUiConfig, AnchorUiNode, AnchorUiPlugin, AnchoredUiNodes};
use moonshine_kind::{GetInstanceCommands, Instance};
use moonshine_view::{ViewOf, Viewable};

pub fn plugin(app: &mut App) {
    app.add_plugins(AnchorUiPlugin::<UiCameraMarker>::new())
        .add_observer(add_health_view)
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
pub struct HealthSectionFull;

#[derive(Component, Default, Clone)]
pub struct HealthSectionEmpty;

#[derive(Component, Default, Clone)]
pub struct ArmorSection;

#[derive(Component, Default, Clone)]
pub struct ArmorSectionInner;

#[derive(Component, Default, Clone, Reflect)]
#[reflect(Component)]
#[type_path = "api"]
pub struct Dummy;

pub fn health_view() -> impl Scene {
    bsn! {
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
        HealthSectionFull
        Node {
            height: Val::Px(8.),
            width: Val::Px(40.),
            border: UiRect::all(Val::Px(1.)),
            padding: UiRect::all(Val::Px(1.)),
        }
        BorderColor::from(Color::Srgba(Srgba::RED))
        Children [
            ArmorSectionInner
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
        HealthSectionEmpty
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
        ArmorSection
        Node {
            height: Val::Px(8.),
            width: Val::Px({resistance as f32 / 2.5})
            border: UiRect::all(Val::Px(1.)),
            padding: UiRect::all(Val::Px(1.)),
        }
        BorderColor::from(Color::Srgba(Srgba::BLUE))
        Children [
            ArmorSectionInner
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
    q_units: Query<(&Health, Option<&Armor>, &Viewable<Health>), Or<(Changed<Health>, Changed<Armor>)>>,
) {
    for (health, armor, model) in q_units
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

        if let Some(armor) = armor {
            for section in armor.iter() {
                sections_armor.push(hud_armor_section(*section))
            }
        }

        commands
            .instance(model.view())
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

fn reset_dummy(mut s_dummy: Single<(&mut Health, &mut Armor), With<Dummy>>) {
    s_dummy.0.current = s_dummy.0.sections;
    s_dummy.1.0 = vec![100, 200, 100]
}

fn add_health_view(unit: On<Add<Health>>, q_health: Query<Instance<Health>>, mut commands: Commands) -> Result {
    let offset = Some(Vec3::new(0., 0.5, 0.));

    let anchor = AnchorUiNode {
        target: unit.entity,
    };
    let view = ViewOf(q_health.get(unit.entity)?);
    commands.spawn_scene(bsn! {
        ~anchor
        ~view
        AnchorUiConfig {
            anchorpoint: AnchorPoint::bottommid(),
            offset: offset,
        }
        @health_view()
    });

    Ok(())
}
