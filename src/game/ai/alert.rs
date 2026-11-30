use crate::PausableSystems;
use crate::game::GameplaySystems;
use crate::game::ai::{AiSystems, UpdatePlannerNextFrame};
use crate::game::navigation::{MoveTowards, Path};
use bevy::ecs::system::{RunSystemOnce, SystemId, SystemParam, SystemState};
use bevy::ecs::world::DeferredWorld;
use bevy::prelude::*;
use bevy_dogoap::prelude::*;
use std::time::Duration;
use crate::game::enemy::{PerceivedPlayerSense, PerceivedPlayerSenseOf};

pub fn plugin(app: &mut App) {
    app.init_resource::<GoToAlertActionSystems>()
        .add_observer(handle_go_to_alert_action)
        .add_observer(complete_go_to_alert_action)
        .add_observer(handle_alert)
        .add_systems(
            Update,
            (
                update_time_since_last_alert,
                update_time_since_last_aquired_player_position,
                update_perceived_player_sense
            )
                .in_set(AiSystems),
        );

    register_components!(
        app,
        [
            AlertConfidence,
            AlertedBy,
            IsAtAlertLocation,
            TimeSinceLastAlert,
            TimeSinceLastAcquiredPlayerPosition
        ]
    );

    register_actions!(app, [GoToAlertAction, LookAroundAction]);
}

#[derive(EntityEvent)]
pub struct Alert {
    #[event_target]
    pub entity: Entity,
    pub origin: AlertOrigin,
    pub info: AlertInfo,
    pub confidence: f64,
}

#[derive(Resource)]
struct GoToAlertActionSystems {
    direction: SystemId<(In<Entity>, In<Dir3>)>,
    position: SystemId<(In<Entity>, In<Vec3>)>,
}

impl FromWorld for GoToAlertActionSystems {
    fn from_world(world: &mut World) -> Self {
        Self {
            direction: world.register_system(go_to_alert_direction),
            position: world.register_system(go_to_alert_position),
        }
    }
}

#[derive(Clone, Default, Reflect, Copy, EnumDatum, Debug)]
pub enum AlertOrigin {
    #[default]
    None,
    Sound,
    Vision,
    Conversation,
}

#[derive(Component, Reflect, Clone, DatumComponent, Deref, DerefMut)]
#[reflect(Component)]
pub struct AlertConfidence(pub f64);

impl AlertConfidence {
    pub fn new(confidence: f64) -> Self {
        Self(confidence.clamp(0.0, 1.0))
    }

    pub fn set(&mut self, confidence: f64) {
        self.0 = confidence.clamp(0.0, 1.0);
    }

    pub fn get(&self) -> f64 {
        self.0
    }
}

#[derive(Component, Reflect, Clone, Default, EnumComponent, Deref, DerefMut)]
#[reflect(Component, Default)]
pub struct AlertedBy(pub AlertOrigin);

#[derive(Component, Reflect, Clone, Default, DatumComponent, Deref, DerefMut)]
#[reflect(Component, Default)]
pub struct IsAtAlertLocation(pub bool);

#[derive(Component, Reflect, Clone, Default, DatumComponent, Deref, DerefMut)]
#[reflect(Component, Default)]
pub struct TimeSinceLastAlert(pub f64);

#[derive(Component, Reflect, Clone, Default, DatumComponent, Deref, DerefMut)]
#[reflect(Component, Default)]
pub struct TimeSinceLastAcquiredPlayerPosition(pub f64);

#[derive(Component, Reflect, Clone, Deref, DerefMut)]
#[reflect(Component)]
pub struct TimeWhenLastAlerted(pub Duration);

#[derive(Component, Reflect, Clone, Deref, DerefMut)]
#[reflect(Component)]
pub struct TimeWhenLastAcquiredPlayerPosition(pub Duration);

#[derive(Component, Reflect, Clone, Debug)]
#[reflect(Component)]
pub enum AlertInfo {
    Direction(Dir3),
    Position(Vec3),
}

#[derive(Component, Reflect, Clone, Deref, DerefMut)]
#[reflect(Component)]
pub struct LastKnownPlayerPosition(pub Vec3);

#[derive(Component, Clone, Reflect, Default, ActionComponent)]
pub struct GoToAlertAction;

#[derive(Component, Clone, Reflect, Default, ActionComponent)]
pub struct LookAroundAction;

fn handle_go_to_alert_action(
    actor: On<Add<GoToAlertAction>>,
    mut commands: Commands,
    systems: Res<GoToAlertActionSystems>,
    q_actors: Query<&AlertInfo>,
) -> Result {
    let alert_info = q_actors.get(actor.entity)?.clone();

    match alert_info {
        AlertInfo::Direction(dir) => {
            commands.run_system_with(systems.direction, (actor.entity.clone(), dir))
        }
        AlertInfo::Position(pos) => {
            commands.run_system_with(systems.position, (actor.entity.clone(), pos))
        }
    };

    Ok(())
}

fn go_to_alert_direction(
    (In(actor), In(dir)): (In<Entity>, In<Dir3>),
    q_actors: Query<&GlobalTransform>,
) -> Result {
    Err(BevyError::warning("alert direction not implemented yet"))
}

fn go_to_alert_position(
    (In(actor), In(pos)): (In<Entity>, In<Vec3>),
    mut commands: Commands,
) -> Result {
    commands.entity(actor).insert(MoveTowards::Position(pos));

    Ok(())
}

fn handle_alert(alert: On<Alert>, mut commands: Commands, time: Res<Time>) {
    let time_when = TimeWhenLastAlerted(time.elapsed());
    let info = alert.info.clone();
    let confidence = AlertConfidence::new(alert.confidence);

    let mut player_info = None;

    if let AlertInfo::Position(pos) = alert.info
        && alert.confidence == 1.
        && matches!(alert.origin, AlertOrigin::Vision)
    {
        let time_when = TimeWhenLastAcquiredPlayerPosition(time.elapsed());
        let player_pos = LastKnownPlayerPosition(pos);
        player_info = Some(bsn! {
            ~time_when
            ~player_pos
        });
    }

    info!(
        "alert: {:?} confidence: {} origin: {:?}",
        info, alert.confidence, alert.origin
    );

    commands.entity(alert.entity).apply_scene(bsn! {
        UpdatePlannerNextFrame
        AlertedBy({alert.origin.clone()})
        ~info
        ~time_when
        ~confidence
        @player_info
    });
}

fn complete_go_to_alert_action(
    event: On<Remove<Path>>,
    mut commands: Commands,
    q_actors: Query<(), With<GoToAlertAction>>,
) {
    if q_actors.contains(event.entity) {
        commands.entity(event.entity).remove::<GoToAlertAction>();
    }
}

fn update_perceived_player_sense(
    mut commands: Commands,
    q_actors: Query<(Entity, &LastKnownPlayerPosition, Option<&PerceivedPlayerSense>), Changed<LastKnownPlayerPosition>>,
    mut q_perceived_player_senses: Query<&mut Transform, With<PerceivedPlayerSenseOf>>,
) -> Result {
    for (actor, player_pos, perceived_player_sense) in q_actors.iter() {
        if let Some(mut perceived_player_sense) = perceived_player_sense.and_then(|sense| q_perceived_player_senses.get_mut(sense.0).ok()) {
            perceived_player_sense.translation = player_pos.0;
            continue;
        }

        commands.spawn_scene(bsn! {
            @PerceivedPlayerSenseOf(actor)
            Transform {
                translation: {player_pos.0},
            }
        });
    }

    Ok(())
}

fn update_time_since_last_alert(
    mut q_actors: Query<(&mut TimeSinceLastAlert, &TimeWhenLastAlerted)>,
    time: Res<Time>,
) {
    for (mut time_since, time_when) in q_actors.iter_mut() {
        time_since.0 = (time.elapsed() - time_when.0).as_secs_f64();
    }
}

fn update_time_since_last_aquired_player_position(
    mut q_actors: Query<(
        &mut TimeSinceLastAcquiredPlayerPosition,
        &TimeWhenLastAcquiredPlayerPosition,
    )>,
    time: Res<Time>,
) {
    for (mut time_since, time_when) in q_actors.iter_mut() {
        time_since.0 = (time.elapsed() - time_when.0).as_secs_f64();
    }
}
