use crate::wfc::Contains;
use crate::wfc::possible_tile::WFCPossibleTile;
use crate::wfc::tile_set::WFCTileSet;
use crate::wfc::tile_state::WFCTileState;
use bevy::prelude::Deref;
use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;

#[derive(Debug, Clone)]
pub struct WFCConstraints<N: Eq + Hash, A: Eq + Hash>(pub Vec<WFCConstraint<N, A>>);

impl<N: Eq + Hash, A: Eq + Hash> Default for WFCConstraints<N, A> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<N: Clone + Eq + Hash + Debug, A: Clone + Eq + Hash + Debug> WFCConstraints<N, A> {
    pub fn get_subset(&self, tile_state: &WFCTileState<A>) -> Option<WFCConstraints<N, A>> {
        let mut constraints = Vec::new();
        for constraint in self
            .0
            .iter()
            .filter(|constraint| constraint.contains(tile_state))
        {
            constraints.push(constraint.clone());
        }

        Some(WFCConstraints(constraints))
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct WFCConstraint<N: Eq + Hash, A: Eq + Hash> {
    pub(crate) type_id: String,
    pub(crate) tile: WFCPossibleTile<A>,
    pub(crate) neighbors: WFCConstraintNeighbors<N, A>,
}

impl<N: Clone + Eq + Hash + Debug, A: Clone + Eq + Hash + Debug> Contains<WFCTileState<A>>
    for WFCConstraint<N, A>
{
    fn contains(&self, other: &WFCTileState<A>) -> bool {
        match other {
            WFCTileState::Open(tile_set) => {
                let Some(settings) = tile_set.0.get(&self.type_id) else {
                    return false;
                };

                self.tile.contains(settings)
            }
            WFCTileState::Collapsed(tile) => {
                let Some(tile) = tile else {
                    return false;
                };

                if tile.0 != self.type_id {
                    return false;
                }

                self.tile.contains(&tile.1)
            }
        }
    }
}

#[derive(Clone, Eq, PartialEq, Deref, Debug)]
pub struct WFCConstraintNeighbors<N: Eq + Hash, A: Eq + Hash>(
    pub(crate) HashMap<N, Option<WFCTileSet<A>>>,
);

impl<N: Eq + Hash, A: Eq + Hash> Default for WFCConstraintNeighbors<N, A> {
    fn default() -> Self {
        Self(HashMap::default())
    }
}
