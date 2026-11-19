use bevy::prelude::*;

mod alert;

pub fn plugin(app: &mut App) {
    app.add_plugins((alert::plugin));
}
