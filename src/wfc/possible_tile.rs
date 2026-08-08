use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use rand::prelude::{SliceRandom, ThreadRng};
use rand::random_range;
use crate::wfc::{Contains};
use crate::wfc::tile::WFCTile;
use crate::wfc::tile_transform::{WFCTileRotation, WFCTileTransform};

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct WFCPossibleTile<A: Eq + Hash>(pub HashMap<A, WFCPossibleTileTransform>);

impl<A: Eq + Hash> From<WFCTile<A>> for WFCPossibleTile<A> {
    fn from(tile: WFCTile<A>) -> Self {
        let mut possible_tile = HashMap::new();
        for (axis, transform) in tile.0.into_iter() {
            possible_tile.insert(axis, transform.into());
        }
        
        Self(possible_tile)
    }
}

impl<A: Eq + Hash + Clone> WFCPossibleTile<A> {
    pub fn merge(&mut self, other: &Self) {
        for (axis, transform_settings) in other.0.iter() {
            let Some(current_transform_settings) = self.0.get_mut(axis) else {
                self.0.insert(axis.clone(), transform_settings.clone());
                continue;
            };

            current_transform_settings.merge(transform_settings)
        }
    }
}

impl<A: Eq + Hash + Default> Default for WFCPossibleTile<A> {
    fn default() -> Self {
        Self(HashMap::from([(
            A::default(),
            WFCPossibleTileTransform::default(),
        )]))
    }
}

impl<A: Eq + Hash + Clone> WFCPossibleTile<A> {
    pub fn collapse(&self, rng: &mut ThreadRng) -> WFCTile<A> {
        let mut items = self.0.clone().into_iter().collect::<Vec<_>>();
        items.shuffle(rng);
        let slice = random_range(0..items.len());

        let slice: &mut [(A, WFCPossibleTileTransform)] = &mut items[0..slice];
        let transform = slice
            .iter()
            .map(|item| (item.0.clone(), item.1.collapse(rng)))
            .collect::<HashMap<A, WFCTileTransform>>();

        WFCTile(transform)
    }
}

impl<A: Eq + Hash> Contains<Self> for WFCPossibleTile<A> {
    fn contains(&self, other: &Self) -> bool {
        other.0.iter().all(|(axis, other_transform)| {
            let Some(transform_settings) = self.0.get(axis) else {
                return false;
            };

            transform_settings.contains(other_transform)
        })
    }
}

impl<A: Eq + Hash> Contains<WFCTile<A>> for WFCPossibleTile<A> {
    fn contains(&self, other: &WFCTile<A>) -> bool {
        other.0.iter().all(|(axis, other_transform)| {
            let Some(transform) = self.0.get(axis) else {
                return false;
            };

            transform.contains(other_transform)
        })
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct WFCPossibleTileTransform {
    pub mirrorable: bool,
    pub rotations: HashSet<WFCTileRotation>,
}

impl From<WFCTileTransform> for WFCPossibleTileTransform {
    fn from(transform: WFCTileTransform) -> Self {
        Self {
            mirrorable: transform.mirrored,
            rotations: HashSet::from([transform.rotation]),
        }
    }   
}

impl Default for WFCPossibleTileTransform {
    fn default() -> Self {
        Self {
            mirrorable: false,
            rotations: HashSet::from([WFCTileRotation::default()]),
        }
    }
}

impl WFCPossibleTileTransform {
    pub fn collapse(&self, rng: &mut ThreadRng) -> WFCTileTransform {
        let mut items = self.rotations.clone().into_iter().collect::<Vec<_>>();
        items.shuffle(rng);
        let Some(rotation) = items.first() else {
            return WFCTileTransform::default();
        };

        WFCTileTransform {
            mirrored: self.mirrorable && random_range(0..2) == 0,
            rotation: *rotation,
        }
    }

    pub fn merge(&mut self, other: &Self) {
        self.mirrorable |= other.mirrorable;
        self.rotations.extend(other.rotations.iter().cloned());
    }

    pub fn to_tile_transforms(&self) -> Vec<WFCTileTransform> {
        let mut tile_transforms = Vec::new();

        let mut mirrored = vec![false];
        if self.mirrorable {
            mirrored.push(true)
        }

        for mirrored in mirrored.iter() {
            for rotation in self.rotations.iter() {
                tile_transforms.push(WFCTileTransform {
                    mirrored: *mirrored,
                    rotation: *rotation,
                });
            }
        }

        tile_transforms
    }
}

impl Contains<Self> for WFCPossibleTileTransform {
    fn contains(&self, other: &Self) -> bool {
        if self.mirrorable < other.mirrorable {
            return false;
        }

        other.rotations.is_subset(&self.rotations)
    }
}

impl Contains<WFCTileTransform> for WFCPossibleTileTransform {
    fn contains(&self, other: &WFCTileTransform) -> bool {
        if self.mirrorable < other.mirrored {
            return false;
        }

        self.rotations.contains(&other.rotation)
    }
}