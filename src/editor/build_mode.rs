use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_input_context::<BuildMode>();
}

#[derive(Component, Default, Clone)]
pub struct BuildMode;