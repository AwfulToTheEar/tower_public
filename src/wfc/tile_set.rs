use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;
use std::marker::Destruct;
use bevy::prelude::Deref;
use rand::prelude::{SliceRandom, ThreadRng};
use crate::wfc::{Contains};
use crate::wfc::possible_tile::WFCPossibleTile;
use crate::wfc::tile::{WFCTile, WithWFCType};
use crate::wfc::tile_state::WFCTileState;

#[derive(Clone, Eq, PartialEq, Deref, Debug)]
pub struct WFCTileSet<A: Eq + Hash>(pub HashMap<String, WFCPossibleTile<A>>);

impl<A: Clone + Eq + Hash + Debug> WFCTileSet<A> {
    pub fn collapse(&self, rng: &mut ThreadRng) -> Option<WithWFCType<WFCTile<A>>> {
        if self.0.is_empty() {
            return None;
        }

        let mut items = self.0.iter().collect::<Vec<_>>();
        items.shuffle(rng);

        let (id, value) = items[0] as (&String, &WFCPossibleTile<A>);

        Some(WithWFCType(id.clone(), value.collapse(rng)))
    }
}

impl<A: Clone + Eq + Hash + Debug> From<WithWFCType<WFCTile<A>>> for WFCTileSet<A> {
    fn from(value: WithWFCType<WFCTile<A>>) -> Self {
        Self(HashMap::from([(value.0, value.1.into())]))
    }
}

impl<A: Clone + Eq + Hash + Debug> Contains<WFCTileState<A>> for WFCTileSet<A> {
    fn contains(&self, other: &WFCTileState<A>) -> bool {
        match other {
            WFCTileState::Open(tile_set) => self.contains(tile_set),
            WFCTileState::Collapsed(tile) => {
                let Some(tile) = tile else {
                    return false;
                };

                self.contains(tile)
            }
        }
    }
}

impl<A: Eq + Hash> Contains<Self> for WFCTileSet<A> {
    fn contains(&self, other: &Self) -> bool {
        other.0.iter().all(|(type_id, other_settings)| {
            let Some(settings) = self.0.get(type_id) else {
                return false;
            };

            settings.contains(other_settings)
        })
    }
}

impl<A: Clone + Eq + Hash + Debug> Contains<WithWFCType<WFCTile<A>>> for WFCTileSet<A> {
    fn contains(&self, other: &WithWFCType<WFCTile<A>>) -> bool {
        let Some(settings) = self.0.get(&other.0) else {
            return false;
        };

        settings.contains(&other.1)
    }
}

impl<A: Eq + PartialEq + Hash> PartialOrd for WFCTileSet<A> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.len().partial_cmp(&other.0.len())
    }

    fn lt(&self, other: &Self) -> bool {
        self.0.len().lt(&other.0.len())
    }

    fn le(&self, other: &Self) -> bool {
        self.0.len().le(&other.0.len())
    }

    fn gt(&self, other: &Self) -> bool {
        self.0.len().gt(&other.0.len())
    }

    fn ge(&self, other: &Self) -> bool {
        self.0.len().ge(&other.0.len())
    }
}

impl<A: Eq + Hash> Ord for WFCTileSet<A> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.len().cmp(&other.0.len())
    }

    fn max(self, other: Self) -> Self
    where
        Self: Sized + Destruct,
    {
        match self.cmp(&other) {
            Ordering::Less => other,
            Ordering::Greater => self,
            Ordering::Equal => self,
        }
    }

    fn min(self, other: Self) -> Self
    where
        Self: Sized + Destruct,
    {
        match self.cmp(&other) {
            Ordering::Less => self,
            Ordering::Greater => other,
            Ordering::Equal => self,
        }
    }

    fn clamp(self, min: Self, max: Self) -> Self
    where
        Self: Sized + Destruct,
    {
        if self < min {
            return min;
        }

        if self > max {
            return max;
        }

        return self;
    }
}