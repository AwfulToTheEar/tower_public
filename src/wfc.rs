use bevy::prelude::*;
use bevy_inspector_egui::egui::IntoAtoms;
use rand::prelude::{SliceRandom, ThreadRng};
use rand::{random_range, rng};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::marker::Destruct;

pub fn plugin(app: &mut App) {}

struct WFCWorld {
    rng: ThreadRng,
    size: UVec3,
    tile_set: WFCTileSet,
    constraints: WFCConstraints,
    data: Vec<WFCTileState>,
}

#[derive(Debug)]
enum WFCWorldCollapseError {
    CouldNotFindTile(usize),
    CouldNotFindNeighbor(usize),
    CouldNotFullyCollapse,
    CouldNotReduceTile(WFCTileStateReduceError),
}

impl From<WFCTileStateReduceError> for WFCWorldCollapseError {
    fn from(value: WFCTileStateReduceError) -> Self {
        Self::CouldNotReduceTile(value)
    }
}

impl WFCWorld {
    pub fn new(size: UVec3, tile_set: WFCTileSet, constraints: WFCConstraints) -> Self {
        let mut data = Vec::new();

        for _ in 0..size.x * size.y * size.z {
            data.push(WFCTileState::Open(tile_set.clone()));
        }

        Self {
            rng: rng(),
            size,
            tile_set,
            constraints,
            data,
        }
    }

    pub fn collapse(&mut self) -> Result<Vec<Option<WithWFCType<WFCTile>>>, WFCWorldCollapseError> {
        while let Some((index, tile_state)) = self.collapse_lowest_cost_tile() {
            let mut reduce_queue = Vec::new();
            let mut reduced_tiles = HashSet::from([index]);
            self.enqueue_neighbors(index, tile_state, &reduced_tiles, &mut reduce_queue);
            while let Some((index, relative_position, tile_state)) = reduce_queue.pop() {
                let neighbor = self
                    .data
                    .get(index)
                    .ok_or_else(|| WFCWorldCollapseError::CouldNotFindNeighbor(index))?
                    .clone();
                self.data
                    .get_mut(index)
                    .ok_or_else(|| WFCWorldCollapseError::CouldNotFindTile(index))?
                    .reduce(relative_position.into(), &tile_state, &self.constraints)?;
                reduced_tiles.insert(index);
                self.enqueue_neighbors(index, neighbor, &reduced_tiles, &mut reduce_queue);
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

    fn collapse_lowest_cost_tile(&mut self) -> Option<(usize, WFCTileState)> {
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
        tile_state: WFCTileState,
        reduced_tiles: &HashSet<usize>,
        reduce_queue: &mut Vec<(usize, WFCConstraintNeighbor, WFCTileState)>,
    ) {
        let mut position = IVec3::ZERO;
        position.x = index as i32 / self.size.x as i32;
        let rest = index as i32 % self.size.x as i32;
        position.y = rest / self.size.y as i32;
        position.z = rest % self.size.y as i32;
        let neighbors = vec![
            (self.get_index(position + IVec3::Y), WFCConstraintNeighbor::Top),
            (self.get_index(position - IVec3::Y), WFCConstraintNeighbor::Bottom),
            (self.get_index(position + IVec3::Z), WFCConstraintNeighbor::Back),
            (self.get_index(position - IVec3::Z), WFCConstraintNeighbor::Front),
            (self.get_index(position + IVec3::X), WFCConstraintNeighbor::Right),
            (self.get_index(position - IVec3::X), WFCConstraintNeighbor::Left),
        ];

        for (index, relative_position) in
            neighbors
                .into_iter()
                .flat_map(|(index, relative_position)| match index {
                    Some(index) if !reduced_tiles.contains(&index) => {
                        Some((index, relative_position))
                    }
                    _ => None,
                })
        {
            reduce_queue.push((index, relative_position, tile_state.clone()));
        }
    }

    fn get_index(&self, vec: IVec3) -> Option<usize> {
        if vec.x < 0
            || vec.x >= self.size.x as i32
            || vec.y < 0
            || vec.y >= self.size.y as i32
            || vec.z < 0
            || vec.z >= self.size.z as i32
        {
            return None;
        }

        return Some(
            (vec.x as u32 * self.size.y * self.size.z + vec.y as u32 * self.size.z + vec.z as u32) as usize,
        );
    }

    pub fn get_position(&self, index: usize) -> UVec3 {
        UVec3::new(
            index as u32 / (self.size.y * self.size.z),
            index as u32 % (self.size.y * self.size.z) / self.size.z,
            index as u32 % (self.size.y * self.size.z) % self.size.z
        )
    }
}

#[derive(Debug, Clone)]
struct WFCConstraints(Vec<WFCConstraint>);

impl WFCConstraints {
    pub fn get_subset(&self, tile_state: &WFCTileState) -> Option<WFCConstraints> {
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

trait Contains<T> {
    fn contains(&self, other: &T) -> bool;
}

#[derive(Clone, Eq, PartialEq, Debug)]
struct WFCConstraint {
    type_id: String,
    tile: WFCPossibleTile,
    neighbors: WFCConstraintNeighbors,
}

impl Contains<WFCTileState> for WFCConstraint {
    fn contains(&self, other: &WFCTileState) -> bool {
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

#[derive(Clone, Eq, PartialEq, Deref, Debug, Default)]
struct WFCConstraintNeighbors(HashMap<WFCConstraintNeighbor, Option<WFCTileSet>>);

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug)]
enum WFCConstraintNeighbor {
    Top,
    Bottom,
    Left,
    Right,
    Front,
    Back,
}

#[derive(Clone, Eq, PartialEq, Debug)]
enum WFCTileState {
    Open(WFCTileSet),
    Collapsed(Option<WithWFCType<WFCTile>>),
}

#[derive(Debug)]
enum WFCTileStateReduceError {
    NoConstraintsForOther(WFCConstraints, WFCTileState),
    AlreadyCollapsed,
}

impl WFCTileState {
    pub fn reduce(
        &mut self,
        neighbor: WFCConstraintNeighbor,
        other: &Self,
        constraints: &WFCConstraints,
    ) -> Result<(), WFCTileStateReduceError> {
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

#[derive(Clone, Eq, PartialEq, Debug)]
struct WithWFCType<T: Clone + Eq + PartialEq + Debug>(String, T);

#[derive(Clone, Eq, PartialEq, Deref, Debug)]
struct WFCTileSet(HashMap<String, WFCPossibleTile>);

impl WFCTileSet {
    pub fn collapse(&self, rng: &mut ThreadRng) -> Option<WithWFCType<WFCTile>> {
        if self.0.is_empty() {
            return None;
        }

        let mut items = self.0.iter().collect::<Vec<_>>();
        items.shuffle(rng);

        let (id, value) = items[0] as (&String, &WFCPossibleTile);

        Some(WithWFCType(id.clone(), value.collapse(rng)))
    }
}

impl Contains<WFCTileState> for WFCTileSet {
    fn contains(&self, other: &WFCTileState) -> bool {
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

impl Contains<Self> for WFCTileSet {
    fn contains(&self, other: &Self) -> bool {
        other.0.iter().all(|(type_id, other_settings)| {
            let Some(settings) = self.0.get(type_id) else {
                return false;
            };

            settings.contains(other_settings)
        })
    }
}

impl Contains<WithWFCType<WFCTile>> for WFCTileSet {
    fn contains(&self, other: &WithWFCType<WFCTile>) -> bool {
        let Some(settings) = self.0.get(&other.0) else {
            return false;
        };

        settings.contains(&other.1)
    }
}

impl PartialOrd for WFCTileSet {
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

impl Ord for WFCTileSet {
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

#[derive(Clone, Eq, PartialEq, Debug)]
struct WFCPossibleTile(HashMap<WFCTileTransformAxis, WFCPossibleTileTransform>);

impl WFCPossibleTile {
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

impl Default for WFCPossibleTile {
    fn default() -> Self {
        Self(HashMap::from([(
            WFCTileTransformAxis::default(),
            WFCPossibleTileTransform::default(),
        )]))
    }
}

impl WFCPossibleTile {
    pub fn collapse(&self, rng: &mut ThreadRng) -> WFCTile {
        let mut items = self.0.clone().into_iter().collect::<Vec<_>>();
        items.shuffle(rng);
        let slice = random_range(0..items.len());

        let slice: &mut [(WFCTileTransformAxis, WFCPossibleTileTransform)] = &mut items[0..slice];
        let transform = slice
            .iter()
            .map(|item| (item.0.clone(), item.1.collapse(rng)))
            .collect::<HashMap<WFCTileTransformAxis, WFCTileTransform>>();

        WFCTile(transform)
    }
}

impl Contains<Self> for WFCPossibleTile {
    fn contains(&self, other: &Self) -> bool {
        other.0.iter().all(|(axis, other_transform)| {
            let Some(transform_settings) = self.0.get(axis) else {
                return false;
            };

            transform_settings.contains(other_transform)
        })
    }
}

impl Contains<WFCTile> for WFCPossibleTile {
    fn contains(&self, other: &WFCTile) -> bool {
        other.0.iter().all(|(axis, other_transform)| {
            let Some(transform) = self.0.get(axis) else {
                return false;
            };

            transform.contains(other_transform)
        })
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
struct WFCPossibleTileTransform {
    mirrorable: bool,
    rotations: HashSet<WFCTileRotation>,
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

#[derive(Clone, Eq, PartialEq, Debug)]
struct WFCTile(HashMap<WFCTileTransformAxis, WFCTileTransform>);

#[derive(Clone, Copy, Eq, PartialEq, Hash, Default, Debug)]
struct WFCTileTransform {
    mirrored: bool,
    rotation: WFCTileRotation,
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Default)]
enum WFCTileTransformAxis {
    #[default]
    X,
    Y,
    Z,
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Default, Debug)]
enum WFCTileRotation {
    #[default]
    Deg0,
    Deg90,
    Deg180,
    Deg270,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_wfc() {
        let mut world = WFCWorld::new(
            UVec3::ONE * 3,
            WFCTileSet(HashMap::from([(
                "Test".to_string(),
                WFCPossibleTile::default(),
            )])),
            WFCConstraints(vec![WFCConstraint {
                type_id: "Test".to_string(),
                neighbors: WFCConstraintNeighbors(HashMap::from([(
                    WFCConstraintNeighbor::Top,
                    None,
                )])),
                tile: WFCPossibleTile::default(),
            }]),
        );

        let collapsed_world = world.collapse();

        assert!(collapsed_world.is_ok());

        let tiles_with_positions = collapsed_world.map(|tiles| {
            tiles.iter().enumerate().map(|(index, tile)| {
                (world.get_position(index), tile.clone())
            }).collect::<Vec<_>>()
        });

        println!("{:?}", tiles_with_positions);

    }
}
