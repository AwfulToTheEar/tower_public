use crate::PausableSystems;
use crate::game::GameplaySystems;
use crate::game::ai::alert::{
    AlertConfidence, AlertOrigin, AlertedBy, GoToAlertAction, IsAtAlertLocation, TimeSinceLastAlert,
};
use crate::game::ai::player::{
    HideFromPlayerAction, IsHiddenFromPlayer, TimeSinceLastAcquiredPlayerPosition,
};
use crate::game::enemy::Enemy;
use bevy::prelude::*;
use bevy_dogoap::planner::Plan;
use bevy_dogoap::plugin::DogoapSystems;
use bevy_dogoap::prelude::*;
use moonshine_kind::{ContainsInstance, Instance, InstanceRef};

pub mod alert;
pub mod player;

pub fn plugin(app: &mut App) {
    app.add_plugins((alert::plugin, player::plugin))
        .configure_sets(
            Update,
            AiSystems.in_set(GameplaySystems).in_set(PausableSystems),
        )
        .add_observer(add_enemy_ai)
        .add_systems(Update, update_planners.in_set(AiSystems))
        .add_systems(
            FixedPreUpdate,
            update_planner_next_tick.after(DogoapSystems::RunPlanner),
        );
}

#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct AiSystems;

#[derive(Component, Default, Clone)]
struct UpdatePlannerNextFrame;

fn add_enemy_ai(enemy: On<Add<Enemy>>, mut commands: Commands, time: Res<Time>) {
    let alert = Goal::from_reqs(&[IsAtAlertLocation::is(true)]);
    let player = Goal::from_reqs(&[IsHiddenFromPlayer::is(true)]);

    let go_to_alert_action = GoToAlertAction::action()
        .with_precondition(TimeSinceLastAlert::is_less(60.))
        .with_precondition(TimeSinceLastAcquiredPlayerPosition::is_more(10.))
        .with_precondition(AlertedBy::is_not(AlertOrigin::None))
        .with_mutator(<IsAtAlertLocation as MutatorTrait<bool>>::set(true));

    let hide_from_player_action = HideFromPlayerAction::action()
        .with_precondition(TimeSinceLastAcquiredPlayerPosition::is_less(5.))
        .with_mutator(<IsHiddenFromPlayer as MutatorTrait<bool>>::set(true));

    let (planner, components) = create_planner!({
        actions: [(GoToAlertAction, go_to_alert_action), (HideFromPlayerAction, hide_from_player_action)],
        state: [AlertConfidence(f64::NAN), AlertedBy(AlertOrigin::None), IsAtAlertLocation(false), TimeSinceLastAlert(f64::NAN), TimeSinceLastAcquiredPlayerPosition(f64::NAN), IsHiddenFromPlayer(false)],
        goals: [player, alert],
    });

    commands.entity(enemy.entity).insert((planner, components));
}

fn update_planners(
    mut commands: Commands,
    time: Res<Time>,
    q_actors: Query<InstanceRef<Planner>>,
    mut timer: Local<Option<Timer>>,
) {
    let timer = timer.get_or_insert(Timer::from_seconds(2., TimerMode::Repeating));

    timer.tick(time.delta());

    if !timer.just_finished() {
        return;
    }

    for planner in q_actors.iter() {
        if planner.current_plan.is_some() {
            continue;
        }

        commands
            .entity(planner.entity())
            .insert(UpdatePlannerNextFrame);
    }
}

fn update_planner_next_tick(
    mut commands: Commands,
    q_actors: Query<Instance<Planner>, With<UpdatePlannerNextFrame>>,
) {
    for planner in q_actors.iter() {
        commands.trigger(UpdatePlan::from(planner.entity()));
        commands
            .entity(planner.entity())
            .remove::<UpdatePlannerNextFrame>()
            .trigger(UpdatePlan::from);
    }
}
