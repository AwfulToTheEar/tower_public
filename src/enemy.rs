use crate::navigation::MoveTowards;
use crate::player::Player;
use avian3d::prelude::LockedAxes;
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_observer(add_enemy_move_towards_player);
}

#[derive(Component, Default, Clone, Reflect)]
#[reflect(Component)]
#[type_path = "api"]
#[require(LockedAxes::ROTATION_LOCKED)]
pub struct Enemy;

fn add_enemy_move_towards_player(
    enemy: On<Add<Enemy>>,
    mut commands: Commands,
    s_player: Single<Entity, With<Player>>,
) {
    commands
        .entity(enemy.entity)
        .insert(MoveTowards(s_player.entity()));
}
