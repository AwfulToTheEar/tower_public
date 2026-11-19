use bevy::ecs::system::{RunSystemOnce, SystemParam, SystemState};
use bevy::prelude::*;
use bevy_dogoap::prelude::*;
use std::time::Duration;

pub fn plugin(app: &mut App) {}

#[derive(Clone, Default, Reflect, Copy, EnumDatum)]
enum AlertOrigin {
    #[default]
    None,
    Sound,
    Vision,
    Conversation,
}

#[derive(Component, Reflect, Clone)]
#[reflect(Component)]
enum AlertInfo {
    Direction(Dir3),
    Position(Vec3),
}

#[derive(Component, Reflect, Clone, Deref, DerefMut)]
#[reflect(Component)]
struct LastKnownPlayerPosition(Vec3);

#[derive(Component, Reflect, Clone, DatumComponent, Deref, DerefMut)]
#[reflect(Component)]
struct AlertConfidence(f64);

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
struct AlertedBy(AlertOrigin);

#[derive(Component, Reflect, Clone, DatumComponent, Deref, DerefMut)]
#[reflect(Component, Default)]
struct TimeWhenLastAlerted(f64);

impl Default for TimeWhenLastAlerted {
    fn default() -> Self {
        Self(f64::NAN)
    }
}

impl From<Duration> for TimeWhenLastAlerted {
    fn from(duration: Duration) -> Self {
        Self(duration.as_secs_f64())
    }
}

#[derive(Component, Reflect, Clone, DatumComponent, Deref, DerefMut)]
#[reflect(Component, Default)]
struct TimeWhenLastAcquiredPlayerPosition(f64);

impl Default for TimeWhenLastAcquiredPlayerPosition {
    fn default() -> Self {
        Self(f64::NAN)
    }
}

impl From<Duration> for TimeWhenLastAcquiredPlayerPosition {
    fn from(duration: Duration) -> Self {
        Self(duration.as_secs_f64())
    }
}

#[derive(Component, Clone, Reflect, Default, ActionComponent)]
struct GoToAlertAction;

#[derive(Component, Clone, Reflect, Default, ActionComponent)]
struct LookAroundAction;

fn handle_go_to_alert_action(
    actor: On<Add<GoToAlertAction>>,
    world: &mut World,
    mut state: SystemState<Query<&AlertInfo>>,
) -> Result {
    let alert_info = state.get(world)?.get(actor.entity)?.clone();

    let result = match alert_info {
        AlertInfo::Direction(dir) => {
            world.run_system_once_with(go_to_alert_direction, (actor.entity.clone(), dir))
        }
        AlertInfo::Position(pos) => {
            world.run_system_once_with(go_to_alert_position, (actor.entity.clone(), pos))
        }
    };

    if result.is_err() {
        return Err(BevyError::error("system failed"));
    }

    if let Ok(result) = result {
        return result;
    }

    Ok(())
}

fn go_to_alert_direction(
    (In(actor), In(dir)): (In<Entity>, In<Dir3>),
    q_actors: Query<(&AlertInfo, &AlertConfidence, &GlobalTransform)>,
) -> Result {
    Ok(())
}

fn go_to_alert_position(
    (In(actor), In(pos)): (In<Entity>, In<Vec3>),
    q_actors: Query<(&AlertInfo, &AlertConfidence, &GlobalTransform)>,
) -> Result {
    Ok(())
}
