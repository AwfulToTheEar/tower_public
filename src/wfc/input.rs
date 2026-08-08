use crate::wfc::constraint::WFCConstraints;
use crate::wfc::prelude::{WFCConstraint, WFCConstraintNeighbors, WFCTileSet, WFCWorldBounds};
use crate::wfc::tile::{WFCTile, WithWFCType};
use crate::wfc::traits::{WFCNeighbors, WFCTilePosition};
use rand::RngExt;
use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;

#[derive(Debug)]
pub struct WFCInput<B, A: Clone + Eq + Hash + Debug> {
    pub bounds: B,
    pub tiles: Vec<WFCInputTile<A>>,
}

impl<B, A> WFCInput<B, A>
where
    B: WFCWorldBounds + Clone + Default,
    A: Clone + Eq + Hash + Debug,
{
    pub fn new<T>(value: HashMap<B, WFCInputTile<A>>) -> Self
    where
        T: WFCTilePosition<B>,
    {
        let Some(mut bounds) = value.keys().cloned().reduce(|a, b| a.containing_bounds(b)) else {
            return Self {
                bounds: B::default(),
                tiles: Vec::new(),
            };
        };

        bounds = bounds.extend();

        let mut tiles = vec![WFCInputTile::Anything; bounds.length()];

        for (position, input_tile) in value.into_iter() {
            let position = T::from_world_bounds(position);
            let Some(index) = position.get_index(&bounds) else {
                continue;
            };

            tiles[index] = input_tile
        }

        Self {
            bounds,
            tiles,
        }
    }
    pub fn get_constraints<N, T>(&self) -> WFCConstraints<N, A>
    where
        N: Clone + Eq + Hash + Debug,
        T: WFCTilePosition<B> + WFCNeighbors<B, N>,
    {
        let mut constraints = WFCConstraints::<N, A>::default();

        for (index, input_tile) in self.tiles.iter().enumerate() {
            let mut tile_constraints = self.get_tile_constraints::<N, T>(index, input_tile);
            constraints.0.append(&mut tile_constraints.0);
        }

        constraints
    }
    fn get_tile_constraints<N, T>(
        &self,
        index: usize,
        input_tile: &WFCInputTile<A>,
    ) -> WFCConstraints<N, A>
    where
        N: Clone + Eq + Hash + Debug,
        T: WFCTilePosition<B> + WFCNeighbors<B, N>,
    {
        let mut constraints = WFCConstraints::<N, A>::default();

        match input_tile {
            WFCInputTile::Tileset(tileset) => {
                for (type_id, possible_tile) in tileset.iter() {
                    constraints.0.push(WFCConstraint {
                        type_id: type_id.clone(),
                        tile: possible_tile.clone(),
                        neighbors: self.get_neighbors::<N, T>(index),
                    })
                }
            }
            WFCInputTile::Tile(WithWFCType(type_id, tile)) => {
                let possible_tile = tile.clone().into();

                constraints.0.push(WFCConstraint {
                    type_id: type_id.clone(),
                    tile: possible_tile,
                    neighbors: self.get_neighbors::<N, T>(index),
                })
            }
            WFCInputTile::Anything | WFCInputTile::Nothing => return constraints,
        }

        constraints
    }

    fn get_neighbors<N, T>(&self, index: usize) -> WFCConstraintNeighbors<N, A>
    where
        N: Clone + Eq + Hash + Debug,
        T: WFCTilePosition<B> + WFCNeighbors<B, N>,
    {
        let position = self.bounds.get_position(index);
        let neighbors = T::from_world_bounds(position).get_neighbors(&self.bounds);

        let mut constraint_neighbors = WFCConstraintNeighbors::<N, A>::default();

        for (neighbor, tileset) in neighbors.into_iter().flat_map(|(index, neighbor)| {
            let Some(index) = index else {
                return None;
            };

            let Some(input_tile) = self.tiles.get(index) else {
                return None;
            };

            let tileset: Option<WFCTileSet<A>> = match input_tile.clone() {
                WFCInputTile::Tileset(tileset) => Some(tileset),
                WFCInputTile::Tile(tile) => Some(tile.into()),
                WFCInputTile::Nothing => None,
                WFCInputTile::Anything => return None,
            };

            Some((neighbor, tileset))
        }) {
            constraint_neighbors.0.insert(neighbor, tileset);
        }

        constraint_neighbors
    }
}

#[derive(Clone, Debug)]
pub enum WFCInputTile<A: Clone + Eq + Hash + Debug> {
    Tileset(WFCTileSet<A>),
    Tile(WithWFCType<WFCTile<A>>),
    Nothing,
    Anything,
}
