use crate::game::GameplaySystems;
use crate::game::ai::{AiSystems, UpdatePlannerNextFrame};
use crate::game::enemy::{ObstacleBoundPointSensorRef, ObstacleBoundPointSensorOf};
use crate::game::navigation::{MoveTowards, Path};
use crate::{PausableSystems, Pause};
use bevy::ecs::system::{RunSystemOnce, SystemId, SystemParam, SystemState};
use bevy::ecs::world::DeferredWorld;
use bevy::prelude::*;
use bevy_dogoap::prelude::*;
use std::time::Duration;
use crate::game::ai::player::{LastKnownPlayerPosition, TimeWhenLastAcquiredPlayerPosition};

pub fn plugin(app: &mut App) {
    app.init_resource::<GoToAlertActionSystems>()
        .add_observer(handle_go_to_alert_action)
        .add_observer(complete_go_to_alert_action)
        .add_observer(handle_alert)
        .add_systems(
            Update,
            (
                (
                    update_time_since_last_alert,
                )
                    .in_set(AiSystems),
                (
                    update_time_when_last_alerted_on_pause,
                )
                    .in_set(GameplaySystems)
                    .run_if(in_state(Pause(true))),
            ),
        );

    register_components!(
        app,
        [
            AlertConfidence,
            AlertedBy,
            IsAtAlertLocation,
            TimeSinceLastAlert
        ]
    );

    register_actions!(app, [GoToAlertAction]);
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

#[derive(Component, Reflect, Clone, Deref, DerefMut)]
#[reflect(Component)]
pub struct TimeWhenLastAlerted(pub Duration);

#[derive(Component, Reflect, Clone, Debug)]
#[reflect(Component)]
pub enum AlertInfo {
    Direction(Dir3),
    Position(Vec3),
}

#[derive(Component, Clone, Reflect, Default, ActionComponent)]
pub struct GoToAlertAction;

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

fn complete_go_to_alert_action(
    event: On<Remove<Path>>,
    mut commands: Commands,
    q_actors: Query<(), With<GoToAlertAction>>,
) {
    if q_actors.contains(event.entity) {
        commands.entity(event.entity).remove::<GoToAlertAction>();
    }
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

    commands.entity(alert.entity).apply_scene(bsn! {
        UpdatePlannerNextFrame
        AlertedBy({alert.origin.clone()})
        ~info
        ~time_when
        ~confidence
        @player_info
    });
}

fn update_time_since_last_alert(
    mut q_actors: Query<(&mut TimeSinceLastAlert, &TimeWhenLastAlerted)>,
    time: Res<Time>,
) {
    for (mut time_since, time_when) in q_actors.iter_mut() {
        time_since.0 = (time.elapsed() - time_when.0).as_secs_f64();
    }
}

fn update_time_when_last_alerted_on_pause(
    mut q_actors: Query<(&TimeSinceLastAlert, &mut TimeWhenLastAlerted)>,
    time: Res<Time>,
) {
    for (time_since, mut time_when) in q_actors.iter_mut() {
        time_when.0 = (time.elapsed() - Duration::from_secs_f64(time_since.0));
    }
}
