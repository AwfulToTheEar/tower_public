use std::collections::HashSet;
use std::fmt::Debug;
use std::hash::Hash;
use std::marker::PhantomData;
use rand::prelude::{SliceRandom, ThreadRng};
use rand::rng;
use crate::wfc::constraint::WFCConstraints;
use crate::wfc::tile::{WFCTile, WithWFCType};
use crate::wfc::tile_set::WFCTileSet;
use crate::wfc::tile_state::{WFCTileState, WFCTileStateReduceError};
use crate::wfc::traits::{WFCNeighbors, WFCTilePosition, WFCWorldBounds};

pub struct WFCWorld<B, N: Clone + Eq + Hash + Debug, T, A: Clone + Eq + Hash + Debug> {
    phantom: PhantomData<(N, T)>,
    rng: ThreadRng,
    pub(crate) bounds: B,
    tile_set: WFCTileSet<A>,
    constraints: WFCConstraints<N, A>,
    data: Vec<WFCTileState<A>>,
}

#[derive(Debug)]
pub enum WFCWorldCollapseError<N: Clone + Eq + Hash + Debug, A: Clone + Eq + Hash + Debug> {
    CouldNotFindTile(usize),
    CouldNotFindNeighbor(usize),
    CouldNotFullyCollapse,
    CouldNotReduceTile(WFCTileStateReduceError<N, A>),
}

impl<N: Clone + Eq + Hash + Debug, A: Clone + Eq + Hash + Debug> From<WFCTileStateReduceError<N, A>>
for WFCWorldCollapseError<N, A>
{
    fn from(value: WFCTileStateReduceError<N, A>) -> Self {
        Self::CouldNotReduceTile(value)
    }
}

impl<B, N, T, A> WFCWorld<B, N, T, A>
where
    B: WFCWorldBounds,
    N: Clone + Eq + Hash + Debug,
    T: WFCTilePosition<B> + WFCNeighbors<B, N>,
    A: Clone + Eq + Hash + Debug,
{
    pub fn new(bounds: B, tile_set: WFCTileSet<A>, constraints: WFCConstraints<N, A>) -> Self {
        let mut data = Vec::new();

        for _ in 0..bounds.length() {
            data.push(WFCTileState::Open(tile_set.clone()));
        }

        Self {
            phantom: PhantomData,
            rng: rng(),
            bounds,
            tile_set,
            constraints,
            data,
        }
    }

    pub fn collapse(
        &mut self,
    ) -> bevy::prelude::Result<Vec<Option<WithWFCType<WFCTile<A>>>>, WFCWorldCollapseError<N, A>> {
        while let Some((index, tile_state)) = self.collapse_lowest_cost_tile() {
            let mut reduce_queue = Vec::new();
            let mut reduced_tiles = HashSet::from([index]);
            self.enqueue_neighbors(index, tile_state, &reduced_tiles, &mut reduce_queue);
            while let Some((index, neighbor, tile_state)) = reduce_queue.pop() {
                let neighbor_state = self
                    .data
                    .get(index)
                    .ok_or_else(|| WFCWorldCollapseError::CouldNotFindNeighbor(index))?
                    .clone();
                self.data
                    .get_mut(index)
                    .ok_or_else(|| WFCWorldCollapseError::CouldNotFindTile(index))?
                    .reduce(neighbor, &tile_state, &self.constraints)?;
                reduced_tiles.insert(index);
                self.enqueue_neighbors(index, neighbor_state, &reduced_tiles, &mut reduce_queue);
            }
        }

        if !self
            .data
            .iter()
            .all(|tile| matches!(tile, WFCTileState::Collapsed(_)))
        {
            return Err(WFCWorldCollapseError::CouldNotFullyCollapse);
        }

        Ok(self
            .data
            .iter()
            .map(|tile| match tile {
                WFCTileState::Collapsed(tile) => tile.clone(),
                _ => panic!("Not a collapsed tile"),
            })
            .collect::<Vec<_>>())
    }

    fn collapse_lowest_cost_tile(&mut self) -> Option<(usize, WFCTileState<A>)> {
        let mut open_tiles = self
            .data
            .iter()
            .enumerate()
            .flat_map(|(index, tile)| match tile {
                WFCTileState::Open(tile_set) => Some((index, tile_set)),
                _ => None,
            })
            .collect::<Vec<_>>();
        open_tiles.shuffle(&mut self.rng);
        let (index, tile_set) = open_tiles.into_iter().min()?;

        let tile = tile_set.collapse(&mut self.rng);

        let collapsed_tile = WFCTileState::Collapsed(tile);

        self.data[index] = collapsed_tile.clone();

        Some((index, collapsed_tile))
    }

    fn enqueue_neighbors(
        &self,
        index: usize,
        tile_state: WFCTileState<A>,
        reduced_tiles: &HashSet<usize>,
        reduce_queue: &mut Vec<(usize, N, WFCTileState<A>)>,
    ) {
        let position = self.bounds.get_position(index);
        let neighbors = T::from_world_bounds(position).get_neighbors(&self.bounds);

        for (index, neighbor) in neighbors
            .into_iter()
            .flat_map(|(index, neighbor)| match index {
                Some(index) if !reduced_tiles.contains(&index) => Some((index, neighbor)),
                _ => None,
            })
        {
            reduce_queue.push((index, neighbor, tile_state.clone()));
        }
    }
}