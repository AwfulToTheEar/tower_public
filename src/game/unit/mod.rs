use bevy::prelude::*;
use bevy_skein::SkeinAppExt;

mod view;

pub fn plugin(app: &mut App) {
    app
        .add_plugins(view::plugin)
        .insert_skein_preset("100 200 100", Armor(vec![100, 200, 100]));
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

#[derive(Component, Default, Clone, Debug, Reflect)]
#[reflect(Component)]
#[relationship_target(relationship=VisionOf, linked_spawn)]
pub struct Visions(Vec<Entity>);
#[derive(Component, FromTemplate, Debug, Reflect)]
#[reflect(Component)]
#[relationship(relationship_target=Visions)]
pub struct VisionOf(pub Entity);

#[derive(EntityEvent)]
pub struct Died(pub Entity);