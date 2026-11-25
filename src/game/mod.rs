mod ai;
pub mod damage;
mod death;
pub mod effects;
mod enemy;
mod hud;
mod map;
pub mod melee;
pub(crate) mod navigation;
mod octree;
pub mod player;
mod post_processing;
pub mod projectile;
mod spacial_audio;
pub mod spawn;
mod unit;
pub mod weapon;
//mod audionimbus;

use crate::game::map::Map;
use crate::game::navigation::{Obstacle, on_world_instance_ready_build_navmesh};
use crate::menus::Menu;
use crate::screens::Screen;
use crate::{AppSystems, PausableSystems, set_state};
use avian3d::prelude::*;
use bevy::camera::visibility::RenderLayers;
use bevy::input::common_conditions::input_just_pressed;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use bevy_asset_loader::prelude::*;
use bevy_dogoap::prelude::DogoapPlugin;
use bevy_hanabi::HanabiPlugin;
use bevy_seedling::SeedlingPlugins;
use bevy_skein::SkeinPlugin;
use bevy_sonus::SonusAudioPlugin;
use bevy_tnua::builtins::{TnuaBuiltinCrouch, TnuaBuiltinDash};
use bevy_tnua::prelude::*;
use bevy_tnua_avian3d::TnuaAvian3dPlugin;
use bevy_tweening::TweeningPlugin;
use vleue_navigator::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_plugins((
        PhysicsPlugins::default(),
        TnuaControllerPlugin::<ControlScheme>::new(FixedUpdate),
        TnuaAvian3dPlugin::new(FixedUpdate),
        SkeinPlugin::default(),
        VleueNavigatorPlugin,
        NavmeshUpdaterPlugin::<Collider, Obstacle>::default(),
        HanabiPlugin,
        DogoapPlugin::default(),
        SonusAudioPlugin { debug: true },
        SeedlingPlugins,
    ))
    .add_plugins((
        player::plugin,
        //post_processing::plugin,
        map::plugin,
        damage::plugin,
        projectile::plugin,
        spawn::plugin,
        unit::plugin,
        weapon::plugin,
        melee::plugin,
        death::plugin,
        hud::plugin,
        navigation::plugin,
        enemy::plugin,
        octree::plugin,
        effects::plugin,
        ai::plugin,
    ))
    .add_plugins((
        spacial_audio::plugin,
        //audionimbus::plugin
    ))
    .init_resource::<Animations>()
    .add_sub_state::<MouseLocked>()
    .init_state::<RoomLoaded>()
    .configure_sets(Update, GameplaySystems.run_if(in_state(Screen::Gameplay)))
    .add_loading_state(
        LoadingState::new(RoomLoaded(false))
            .load_collection::<RoomAssets>()
            .continue_to_state(RoomLoaded(true)),
    )
    .add_observer(run_animation)
    .add_observer(despawn_link)
    .add_systems(
        OnEnter(Screen::Gameplay),
        (startup.spawn(), load_animations),
    )
    .add_systems(
        OnEnter(Menu::None),
        set_state(MouseLocked(true)).run_if(in_state(Screen::Gameplay)),
    )
    .add_systems(
        OnEnter(Menu::Pause),
        set_state(MouseLocked(false)).run_if(in_state(Screen::Gameplay)),
    )
    .add_systems(OnEnter(MouseLocked(true)), lock_cursor)
    .add_systems(OnEnter(MouseLocked(false)), unlock_cursor)
    .add_systems(
        Update,
        (
            (despawn_after_done, despawn_on_collision, despawn_next_tick)
                .in_set(AppSystems::Update),
            tick_despawn_after.in_set(AppSystems::TickTimers),
        )
            .in_set(PausableSystems)
            .in_set(GameplaySystems),
    );
}

#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct GameplaySystems;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, SubStates)]
#[source(Screen = Screen::Gameplay)]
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
    Dash(TnuaBuiltinDash),
}

#[derive(PhysicsLayer, Default)]
pub enum GameLayer {
    #[default]
    Default, // Layer 0 - the default layer that objects are assigned to
    Player,
    Obstacles,
    Ground,
    Vision,
}

#[derive(Component, Reflect, Default, Clone, Debug)]
#[reflect(Component)]
#[type_path = "api"]
#[require(RenderLayers::layer(1))]
pub struct Test;

#[derive(Component, Clone)]
pub struct DespawnAfter(pub Timer);

impl Default for DespawnAfter {
    fn default() -> Self {
        Self(Timer::from_seconds(1., TimerMode::Once))
    }
}

#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
pub struct DespawnOnCollision;

#[derive(Component, Default, Clone)]
pub struct DespawnNextTick;

#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
pub struct DespawnLink(pub Entity);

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
        DespawnOnExit<Screen>(Screen::Gameplay)
        WorldAssetRoot("test.gltf#Scene0")
        on(on_world_instance_ready_build_navmesh)
        --
        DespawnOnExit<Screen>(Screen::Gameplay)
        WorldAssetRoot("player.gltf#Scene0")
        Transform {
            translation: Vec3::new(1., 1., 2.)
        }
        --
        /*DespawnOnExit<Screen>(Screen::Gameplay)
        WorldAssetRoot("enemy.gltf#Scene0")
        Transform {
            translation: Vec3::new(-5., 0.1, -5.)
        }
        --
        DespawnOnExit<Screen>(Screen::Gameplay)
        WorldAssetRoot("enemy.gltf#Scene0")
        Transform {
            translation: Vec3::new(-20., 0.1, -5.)
        }
        --
        DespawnOnExit<Screen>(Screen::Gameplay)
        WorldAssetRoot("enemy.gltf#Scene0")
        Transform {
            translation: Vec3::new(-10., 0.1, -13.)
        }*/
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

fn despawn_on_collision(
    mut commands: Commands,
    q_despawn_on_collision: Query<(Entity, &CollidingEntities), With<DespawnOnCollision>>,
) {
    for (entity, colliding_entities) in q_despawn_on_collision.iter() {
        if colliding_entities.0.is_empty() {
            continue;
        }

        commands.entity(entity).despawn();
    }
}

fn despawn_after_done(mut commands: Commands, q_despawn_after: Query<(Entity, &DespawnAfter)>) {
    for (entity, despawn_after) in q_despawn_after.iter() {
        if !despawn_after.0.is_finished() {
            continue;
        }

        commands.entity(entity).despawn()
    }
}

fn tick_despawn_after(mut q_despawn_after: Query<&mut DespawnAfter>, time: Res<Time>) {
    for mut despawn_after in q_despawn_after.iter_mut() {
        despawn_after.0.tick(time.delta());
    }
}

fn despawn_link(
    link: On<Despawn<DespawnLink>>,
    mut commands: Commands,
    q_despawn_links: Query<&DespawnLink>,
) {
    let link_target = q_despawn_links.get(link.entity).unwrap();

    commands.entity(link_target.0).try_despawn();
}

pub fn despawn_next_tick(
    mut commands: Commands,
    q_despawn_next_ticks: Query<Entity, With<DespawnNextTick>>,
) {
    for entity in q_despawn_next_ticks.iter() {
        commands.entity(entity).despawn();
    }
}
