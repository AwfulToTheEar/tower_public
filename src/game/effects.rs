use bevy::asset::AssetPath;
use bevy::color::palettes;
use bevy::prelude::*;
use bevy_hanabi::prelude::*;

pub fn plugin(app: &mut App) {
    app.init_resource::<Effects>();
}

#[derive(Resource)]
pub struct Effects {
    pub explosion: Handle<EffectAsset>,
}

impl FromWorld for Effects {
    fn from_world(world: &mut World) -> Self {
        let mut effects = world.get_resource_mut::<Assets<EffectAsset>>().unwrap();

        Self {
            explosion: effects.add(create_explosion_effect()),
        }
    }
}

fn create_explosion_effect() -> EffectAsset {
    let writer = ExprWriter::new();

    let init_pos = SetAttributeModifier::new(Attribute::POSITION, writer.lit(Vec3::ZERO).expr());

    let age = writer.lit(0.).expr();
    let init_age = SetAttributeModifier::new(Attribute::AGE, age);

    // Give a bit of variation by randomizing the lifetime per particle
    let lifetime = writer.lit(0.1).uniform(writer.lit(0.15)).expr();
    let init_lifetime = SetAttributeModifier::new(Attribute::LIFETIME, lifetime);

    let spawner = SpawnerSettings::once(1.0.into());

    EffectAsset::new(32, spawner, writer.finish())
        .with_name("Explosion")
        .init(init_pos)
        .init(init_age)
        .init(init_lifetime)
        .render(ColorOverLifetimeModifier {
            gradient: bevy_hanabi::Gradient::linear(
                palettes::tailwind::RED_950.to_vec4(),
                Vec4::ONE,
            ),
            blend: ColorBlendMode::Overwrite,
            mask: ColorBlendMask::RGBA,
        })
        .render(SizeOverLifetimeModifier {
            gradient: bevy_hanabi::Gradient::linear(Vec3::ZERO, Vec3::ONE * 2.),
            screen_space_size: false,
        })
}
