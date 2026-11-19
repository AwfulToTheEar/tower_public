use bevy::prelude::*;
use crate::audio::SoundEffect;

pub fn plugin(app: &mut App) {
    app.init_resource::<SpacialAudioTemplates>();
}

#[derive(Resource)]
pub struct SpacialAudioTemplates {
    pub effect: Entity,
}

impl FromWorld for SpacialAudioTemplates {
    fn from_world(world: &mut World) -> Self {
        Self {
            effect: world.spawn_scene(effect_template()).unwrap().id()
        }
    }
}

fn effect_template() -> impl Scene {
    bsn! {
        PlaybackSettings::DESPAWN
        SoundEffect
    }
}