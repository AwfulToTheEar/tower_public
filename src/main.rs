#![feature(const_destruct)]

#[cfg(feature = "dev")]
mod dev_tools;
mod map;
mod player;
mod post_processing;
mod wfc;

use avian3d::PhysicsPlugins;
use bevy::camera::visibility::RenderLayers;
use bevy::input::common_conditions::input_just_pressed;
use bevy::window::CursorOptions;
use bevy::{prelude::*, world_serialization::WorldInstanceReady};
use bevy_asset_loader::prelude::*;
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
            post_processing::plugin,
            map::plugin,
            #[cfg(feature = "dev")]
            dev_tools::plugin,
        ))
        .init_resource::<Animations>()
        .init_state::<MouseLocked>()
        .init_state::<RoomLoaded>()
        .add_loading_state(
            LoadingState::new(RoomLoaded(false))
                .load_collection::<RoomAssets>()
                .continue_to_state(RoomLoaded(true)),
        )
        .add_observer(run_animation)
        .add_systems(Startup, (startup.spawn(), load_animations))
        .add_systems(OnEnter(MouseLocked(true)), hide_cursor)
        .add_systems(OnEnter(MouseLocked(false)), show_cursor)
        .add_systems(
            Update,
            (
                toggle_mouse_locked.run_if(input_just_pressed(KeyCode::Escape)),
                lock_cursor.run_if(in_state(MouseLocked(true))),
            ),
        )
        .run();
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, States)]
struct MouseLocked(pub bool);

impl Default for MouseLocked {
    fn default() -> Self {
        Self(true)
    }
}

#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
struct RoomLoaded(pub bool);

#[derive(AssetCollection, Resource)]
struct RoomAssets {
    #[asset(path = "rooms/room_r.gltf")]
    room: Handle<Gltf>,
}

#[derive(TnuaScheme)]
#[scheme(basis = TnuaBuiltinWalk)]
pub enum ControlScheme {
    Crouch(TnuaBuiltinCrouch),
}

#[derive(Component, Reflect, Default, Clone, Debug)]
#[reflect(Component)]
#[type_path = "api"]
#[require(RenderLayers::layer(1))]
pub struct Test;

#[derive(Resource, Default, Clone, Debug)]
struct Animations(Vec<Handle<AnimationClip>>);

fn toggle_mouse_locked(
    mouse_locked: Res<State<MouseLocked>>,
    mut next_mouse_locked: ResMut<NextState<MouseLocked>>,
) {
    next_mouse_locked.set(MouseLocked(!mouse_locked.0));
}

fn hide_cursor(mut s_cursor: Single<&mut CursorOptions>) {
    s_cursor.visible = false;
}

fn show_cursor(mut s_cursor: Single<&mut CursorOptions>) {
    s_cursor.visible = true;
}

pub fn lock_cursor(mut s_window: Single<&mut Window>) {
    let cursor_pos = Some(s_window.size() / 2.);
    s_window.set_cursor_position(cursor_pos);
}

fn startup() -> impl SceneList {
    bsn_list! {
        WorldAssetRoot("test.gltf#Scene0"),
        WorldAssetRoot("player.gltf#Scene0")
        Transform {
            translation: Vec3::new(1., 2., 2.)
        }
    }
}

fn load_animations(asset_server: Res<AssetServer>, mut animations: ResMut<Animations>) {
    animations
        .0
        .push(asset_server.load("player.gltf#Animation0"));
}

fn run_animation(
    animatable: On<Add, AnimationPlayer>,
    mut commands: Commands,
    animations: Res<Animations>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut q_animation_players: Query<&mut AnimationPlayer>,
) {
    let Ok(mut animation_player) = q_animation_players.get_mut(animatable.entity) else {
        return;
    };

    let Some(animation_clip) = animations.0.first() else {
        return;
    };

    let (graph, animation_index) = AnimationGraph::from_clip(animation_clip.clone());
    animation_player.play(animation_index).repeat();

    commands
        .entity(animatable.entity)
        .insert(AnimationGraphHandle(graphs.add(graph)));
}
