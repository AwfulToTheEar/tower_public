use bevy::app::App;

mod traits;
mod constraint;
mod neighbors;
mod tile_set;
mod possible_tile;
mod tile_state;
mod tile;
mod tile_transform;
mod world;

#[cfg(test)]
mod tests;
mod input;

pub fn plugin(app: &mut App) {}

pub trait Contains<T> {
    fn contains(&self, other: &T) -> bool;
}

pub mod prelude {
    pub use super::traits::*;
    pub use super::constraint::*;
    pub use super::tile_set::*;
    pub use super::tile::*;
}