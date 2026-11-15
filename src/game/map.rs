use crate::game::GameLayer;
use avian3d::prelude::CollisionLayers;
use bevy::prelude::*;
use bevy_skein::SkeinAppExt;

pub fn plugin(app: &mut App) {
    app.insert_skein_preset(
        "Ground",
        CollisionLayers::new([GameLayer::Default, GameLayer::Ground], GameLayer::Default),
    );
}

#[derive(Component, Reflect, Default, Clone, Debug)]
#[reflect(Component, Default)]
#[type_path = "api"]
pub struct Ground;

#[derive(Component, Default, Clone)]
pub struct Map;
