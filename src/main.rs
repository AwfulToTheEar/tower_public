#[cfg(feature = "dev")]
mod dev_tools;
mod player;

use avian3d::PhysicsPlugins;
use bevy::{prelude::*, world_serialization::WorldInstanceReady};
use bevy_enhanced_input::EnhancedInputPlugin;
use bevy_skein::SkeinPlugin;
use bevy_tnua::builtins::{TnuaBuiltinCrouch, TnuaBuiltinWalk};
use bevy_tnua::prelude::*;
use bevy_tnua_avian3d::prelude::*;
use bevy_tweening::TweeningPlugin;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            PhysicsPlugins::default(),
            EnhancedInputPlugin,
            TnuaControllerPlugin::<ControlScheme>::new(FixedUpdate),
            TnuaAvian3dPlugin::new(FixedUpdate),
            TweeningPlugin,
            SkeinPlugin::default(),
        ))
        .add_plugins((
            player::plugin,
            #[cfg(feature = "dev")]
            dev_tools::plugin,
        ))
        .add_systems(Startup, startup.spawn())
        .run();
}

#[derive(TnuaScheme)]
#[scheme(basis = TnuaBuiltinWalk)]
pub enum ControlScheme {
    Crouch(TnuaBuiltinCrouch)
}

fn startup() -> impl Scene {
    bsn! {
        WorldAssetRoot("test.gltf#Scene0")
    }
}
