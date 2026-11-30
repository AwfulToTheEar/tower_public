use crate::PausableSystems;
use crate::game::GameplaySystems;
use crate::game::ai::alert::{
    AlertConfidence, AlertOrigin, AlertedBy, GoToAlertAction, IsAtAlertLocation,
    TimeSinceLastAcquiredPlayerPosition, TimeSinceLastAlert,
};
use crate::game::enemy::Enemy;
use bevy::prelude::*;
use bevy_dogoap::plugin::DogoapSystems;
use bevy_dogoap::prelude::*;
use moonshine_kind::Instance;

pub mod alert;

pub fn plugin(app: &mut App) {
    app.add_plugins((alert::plugin))
        .configure_sets(
            Update,
            AiSystems.in_set(GameplaySystems).in_set(PausableSystems),
        )
        .add_observer(add_enemy_ai)
        .add_systems(FixedPreUpdate, update_planner_next_tick.after(DogoapSystems::RunPlanner));
}

#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct AiSystems;

#[derive(Component, Default, Clone)]
struct UpdatePlannerNextFrame;

fn add_enemy_ai(enemy: On<Add<Enemy>>, mut commands: Commands, time: Res<Time>) {
    let goal = Goal::from_reqs(&[IsAtAlertLocation::is(true)]);

    let go_to_alert_action = GoToAlertAction::action()
        .with_precondition(TimeSinceLastAlert::is_less(5.))
        .with_precondition(AlertedBy::is_not(AlertOrigin::None))
        .with_mutator(<IsAtAlertLocation as MutatorTrait<bool>>::set(true));

    let (planner, components) = create_planner!({
        actions: [(GoToAlertAction, go_to_alert_action)],
        state: [AlertConfidence(f64::NAN), AlertedBy(AlertOrigin::None), IsAtAlertLocation(false), TimeSinceLastAlert(f64::NAN), TimeSinceLastAcquiredPlayerPosition(f64::NAN)],
        goals: [goal],
    });

    commands.entity(enemy.entity).insert((planner, components));
}

fn update_planner_next_tick(
    mut commands: Commands,
    mut q_actors: Query<Instance<Planner>, With<UpdatePlannerNextFrame>>,
) {
    for planner in q_actors.iter_mut() {
        commands.trigger(UpdatePlan::from(planner.entity()));
        commands
            .entity(planner.entity())
            .remove::<UpdatePlannerNextFrame>()
            .trigger(UpdatePlan::from);
    }
}
