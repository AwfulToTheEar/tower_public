use bevy::prelude::*;
use bevy_skein::SkeinAppExt;

pub fn plugin(app: &mut App) {
    app.insert_skein_preset("100 200 100", Armor(vec![100, 200, 100]));
}

#[derive(Component, Default, Clone, Debug, Reflect)]
#[reflect(Component)]
#[type_path = "api"]
pub struct Health {
    pub sections: u8,
    pub current: u8,
}

#[derive(Component, Default, Clone, Debug, Deref, DerefMut, Reflect)]
#[reflect(Component)]
#[type_path = "api"]
pub struct Armor(pub Vec<u32>);

#[derive(EntityEvent)]
pub struct Died(pub Entity);