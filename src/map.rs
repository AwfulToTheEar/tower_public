use bevy::prelude::*;

pub fn plugin(app: &mut App) {

}

#[derive(Component, Reflect, Default, Clone, Debug)]
#[reflect(Component, Default)]
#[type_path = "api"]
pub struct Ground;

#[derive(Component, Default, Clone)]
pub struct Map;