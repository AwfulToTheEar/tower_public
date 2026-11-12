mod audio;
mod damage;
mod death;
#[cfg(feature = "dev")]
mod dev_tools;
mod enemy;
mod game;
mod hud;
mod map;
mod navigation;
mod player;
mod post_processing;
mod projectile;
mod spawn;
mod unit;
mod weapon;
mod octree;

use crate::map::Map;
use crate::navigation::{Obstacle, on_world_instance_ready_build_navmesh};
use avian3d::PhysicsPlugins;
use avian3d::prelude::Collider;
use bevy::camera::visibility::RenderLayers;
use bevy::input::common_conditions::input_just_pressed;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use bevy::{prelude::*, world_serialization::WorldInstanceReady};
use bevy_asset_loader::prelude::*;
use bevy_enhanced_input::EnhancedInputPlugin;
use bevy_skein::SkeinPlugin;
use bevy_tnua::builtins::{TnuaBuiltinCrouch, TnuaBuiltinWalk};
use bevy_tnua::prelude::*;
use bevy_tnua_avian3d::prelude::*;
use bevy_tweening::TweeningPlugin;
use vleue_navigator::VleueNavigatorPlugin;
use vleue_navigator::prelude::*;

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
            VleueNavigatorPlugin,
            NavmeshUpdaterPlugin::<Collider, Obstacle>::default(),
        ))
        .add_plugins((
            player::plugin,
            //post_processing::plugin,
            map::plugin,
            audio::plugin,
            damage::plugin,
            game::plugin,
            projectile::plugin,
            spawn::plugin,
            unit::plugin,
            weapon::plugin,
            death::plugin,
            hud::plugin,
            navigation::plugin,
            enemy::plugin,
            octree::plugin,
            #[cfg(feature = "dev")]
            dev_tools::plugin,
        ))
        .init_resource::<Animations>()
        .init_state::<Pause>()
        .init_state::<MouseLocked>()
        .init_state::<RoomLoaded>()
        .add_loading_state(
            LoadingState::new(RoomLoaded(false))
                .load_collection::<RoomAssets>()
                .continue_to_state(RoomLoaded(true)),
        )
        .add_observer(run_animation)
        .add_systems(Startup, (startup.spawn(), load_animations))
        .add_systems(OnEnter(MouseLocked(true)), lock_cursor)
        .add_systems(OnEnter(MouseLocked(false)), unlock_cursor)
        .add_systems(
            Update,
            (toggle_mouse_locked.run_if(input_just_pressed(KeyCode::Escape)),),
        ) // Order new `AppSystems` variants by adding them here:
        .configure_sets(Update, (AppSystems::TickTimers, AppSystems::Update).chain())
        // Set up the `Pause` state.
        .configure_sets(Update, PausableSystems.run_if(in_state(Pause(false))))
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

fn lock_cursor(mut s_primary_cursor_options: Single<&mut CursorOptions, With<PrimaryWindow>>) {
    s_primary_cursor_options.grab_mode = CursorGrabMode::Locked;
    s_primary_cursor_options.visible = false;
}

fn unlock_cursor(mut s_primary_cursor_options: Single<&mut CursorOptions, With<PrimaryWindow>>) {
    s_primary_cursor_options.grab_mode = CursorGrabMode::None;
    s_primary_cursor_options.visible = true;
}

fn startup() -> impl SceneList {
    bsn_list! {
        Map
        WorldAssetRoot("test.gltf#Scene0")
        on(on_world_instance_ready_build_navmesh)
        --
        WorldAssetRoot("player.gltf#Scene0")
        Transform {
            translation: Vec3::new(1., 1., 2.)
        }
        --
        WorldAssetRoot("enemy.gltf#Scene0")
        Transform {
            translation: Vec3::new(-5., 0.1, -5.)
        }
        --
        WorldAssetRoot("enemy.gltf#Scene0")
        Transform {
            translation: Vec3::new(-20., 0.1, -5.)
        }
        --
        WorldAssetRoot("enemy.gltf#Scene0")
        Transform {
            translation: Vec3::new(-10., 0.1, -13.)
        }
    }
}

fn load_animations(asset_server: Res<AssetServer>, mut animations: ResMut<Animations>) {
    animations
        .0
        .push(asset_server.load("player.gltf#Animation0"));
}

fn run_animation(
    animatable: On<Add<AnimationPlayer>>,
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
