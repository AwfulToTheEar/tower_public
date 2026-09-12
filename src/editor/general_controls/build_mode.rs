use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;
use std::marker::PhantomData;

pub fn plugin<M: Send + Sync + 'static>(app: &mut App) {
    app.add_input_context::<BuildMode<M>>();
}

#[derive(Component, Default, Clone)]
pub struct BuildMode<M>(PhantomData<M>);
