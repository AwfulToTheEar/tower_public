use std::fmt::Debug;
use std::hash::Hash;
use bevy::prelude::Component;
use crate::wfc::tile_set::WFCTileSet;
use crate::wfc::{Contains};
use crate::wfc::constraint::WFCConstraints;
use crate::wfc::tile::{WFCTile, WithWFCType};

#[derive(Component, Clone, Eq, PartialEq, Debug)]
pub enum WFCTileState<A: Clone + Eq + PartialEq + Debug + Hash> {
    Open(WFCTileSet<A>),
    Collapsed(Option<WithWFCType<WFCTile<A>>>),
}

#[derive(Debug)]
pub enum WFCTileStateReduceError<N: Clone + Eq + Hash + Debug, A: Clone + Eq + Hash + Debug> {
    NoConstraintsForOther(WFCConstraints<N, A>, WFCTileState<A>),
    AlreadyCollapsed,
}

impl<A: Clone + Eq + Hash + Debug> WFCTileState<A> {
    pub fn reduce<N: Clone + Eq + Hash + Debug>(
        &mut self,
        neighbor: N,
        other: &Self,
        constraints: &WFCConstraints<N, A>,
    ) -> bevy::prelude::Result<(), WFCTileStateReduceError<N, A>> {
        let mut subset = constraints.get_subset(other).ok_or_else(|| {
            WFCTileStateReduceError::NoConstraintsForOther(constraints.clone(), other.clone())
        })?;

        let Some(new_tile_state) = subset
            .0
            .iter_mut()
            .flat_map(|constraint| {
                constraint
                    .neighbors
                    .0
                    .get_mut(&neighbor)
                    .map(|maybe_tile_set| {
                        let Some(tile_set) = maybe_tile_set else {
                            return WFCTileState::Collapsed(None);
                        };

                        if tile_set.contains(self) {
                            return self.clone();
                        }

                        return WFCTileState::Open(tile_set.clone());
                    })
            })
            .reduce(|mut acc, tile_state| {
                if acc == tile_state {
                    return acc;
                }

                let WFCTileState::Open(tile_set) = &mut acc else {
                    return acc;
                };

                let WFCTileState::Open(next_tile_set) = tile_state else {
                    return tile_state;
                };

                for (type_id, settings) in next_tile_set.iter() {
                    let Some(current_settings) = tile_set.0.get_mut(type_id) else {
                        tile_set.0.insert(type_id.clone(), settings.clone());
                        continue;
                    };

                    current_settings.merge(settings);
                }

                acc
            })
        else {
            return Ok(());
        };

        *self = new_tile_state;
        Ok(())
    }
}