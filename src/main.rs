mod audio;
#[cfg(feature = "dev")]
mod dev_tools;
pub mod game;
mod menus;
pub mod pregame;
mod screens;
mod theme;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::state::state::FreelyMutableState;
use bevy_enhanced_input::EnhancedInputPlugin;
use bevy_tweening::TweeningPlugin;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, EnhancedInputPlugin, TweeningPlugin))
        .add_plugins((
            pregame::plugin,
            game::plugin,
            audio::plugin,
            menus::plugin,
            screens::plugin,
            theme::plugin,
            #[cfg(feature = "dev")]
            dev_tools::plugin,
        ))
        .init_state::<Pause>()
        // Order new `AppSystems` variants by adding them here:
        .configure_sets(Update, (AppSystems::TickTimers, AppSystems::Update).chain())
        // Set up the `Pause` state.
        .configure_sets(Update, PausableSystems.run_if(in_state(Pause(false))))
        .add_systems(Startup, spawn_camera)
        .run();
}

/// High-level groupings of systems for the app in the `Update` schedule.
/// When adding a new variant, make sure to order it in the `configure_sets`
/// call above.
#[derive(SystemSet, Debug, Clone, Copy, Eq, PartialEq, Hash, PartialOrd, Ord)]
enum AppSystems {
    /// Tick timers.
    TickTimers,
    /// Do everything else (consider splitting this into further variants).
    Update,
}

/// Whether or not the game is paused.
#[derive(States, Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
struct Pause(pub bool);

/// A system set for systems that shouldn't run while the game is paused.
#[derive(SystemSet, Copy, Clone, Eq, PartialEq, Hash, Debug)]
struct PausableSystems;

#[derive(Component, Default, Clone)]
pub struct MenuCamera;

pub fn set_state<'w, S: FreelyMutableState>(state: S) -> impl Fn(&mut World) {
    move |world: &mut World| {
        let Some(mut next_state) = world.get_resource_mut::<NextState<S>>() else {
            return;
        };

        next_state.set(state.clone());
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        #MenuCamera
        MenuCamera
        Camera2d
        Camera {
            order: 10
        }
        RenderLayers::none()
    });
}
