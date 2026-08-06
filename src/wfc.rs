use bevy::prelude::*;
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
    CouldNotFindTile,
    CouldNotFindNeighbor,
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
            let mut reduced_tiles = HashSet::new();
            self.enqueue_neighbors(index, tile_state, &mut reduced_tiles, &mut reduce_queue);
            while let Some((index, relative_position, tile_state)) = reduce_queue.pop() {
                let neighbor = self
                    .data
                    .get(index)
                    .ok_or_else(|| WFCWorldCollapseError::CouldNotFindNeighbor)?
                    .clone();
                self.enqueue_neighbors(index, neighbor, &mut reduced_tiles, &mut reduce_queue);
                self.data
                    .get_mut(index)
                    .ok_or_else(|| WFCWorldCollapseError::CouldNotFindTile)?
                    .reduce(relative_position.into(), &tile_state, &self.constraints)?;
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
        let (index, tile_set) = self
            .data
            .iter()
            .flat_map(|tile| match tile {
                WFCTileState::Open(tile_set) => Some(tile_set),
                _ => None,
            })
            .enumerate()
            .min()?;

        println!("{:?}", index);

        let tile = tile_set.collapse(&mut self.rng);

        let collapsed_tile = WFCTileState::Collapsed(tile);

        self.data[index] = collapsed_tile.clone();

        Some((index, collapsed_tile))
    }

    fn enqueue_neighbors(
        &self,
        index: usize,
        tile_state: WFCTileState,
        reduced_tiles: &mut HashSet<usize>,
        reduce_queue: &mut Vec<(usize, IVec3, WFCTileState)>,
    ) {
        let mut position = IVec3::ZERO;
        position.x = index as i32 / self.size.x as i32;
        let rest = index as i32 % self.size.x as i32;
        position.y = rest / self.size.y as i32;
        position.z = rest % self.size.y as i32;
        let neighbors = vec![
            (self.get_index(position + IVec3::Y), IVec3::Y),
            (self.get_index(position - IVec3::Y), -IVec3::Y),
            (self.get_index(position + IVec3::Z), IVec3::Z),
            (self.get_index(position - IVec3::Z), -IVec3::Z),
            (self.get_index(position + IVec3::X), IVec3::X),
            (self.get_index(position - IVec3::X), -IVec3::X),
        ];

        let current_checked_tiles = reduced_tiles.clone();

        for (index, relative_position) in
            neighbors
                .into_iter()
                .flat_map(|(index, relative_position)| match index {
                    Some(index) if !current_checked_tiles.contains(&index) => {
                        Some((index, relative_position))
                    }
                    _ => None,
                })
        {
            reduce_queue.push((index, relative_position, tile_state.clone()));
        }
    }

    fn get_index(&self, vec: IVec3) -> Option<usize> {
        if vec.x < 0 || vec.y < 0 || vec.z < 0 {
            return None;
        }

        return Some(
            (vec.x as u32 * self.size.x + vec.y as u32 * self.size.y + vec.z as u32) as usize,
        );
    }
}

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

#[derive(Clone, Eq, PartialEq)]
struct WFCConstraint {
    type_id: String,
    settings: WFCPossibleTileSettings,
    neighbors: WFCConstraintNeighbors,
}

impl Contains<WFCTileState> for WFCConstraint {
    fn contains(&self, other: &WFCTileState) -> bool {
        match other {
            WFCTileState::Open(tile_set) => {
                let Some(settings) = tile_set.0.get(&self.type_id) else {
                    return false;
                };

                self.settings.contains(settings)
            }
            WFCTileState::Collapsed(tile) => {
                let Some(tile) = tile else {
                    return false;
                };

                if tile.0 != self.type_id {
                    return false;
                }

                self.settings.contains(&tile.1)
            }
        }
    }
}

#[derive(Clone, Eq, PartialEq, Deref)]
struct WFCConstraintNeighbors(HashMap<WFCConstraintNeighbor, WFCTileSet>);

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
enum WFCConstraintNeighbor {
    Top,
    Bottom,
    Left,
    Right,
    Front,
    Back,
}

impl From<IVec3> for WFCConstraintNeighbor {
    fn from(vec: IVec3) -> Self {
        match (vec.x, vec.y, vec.z) {
            (1, _, _) => WFCConstraintNeighbor::Right,
            (-1, _, _) => WFCConstraintNeighbor::Left,
            (_, 1, _) => WFCConstraintNeighbor::Top,
            (_, -1, _) => WFCConstraintNeighbor::Bottom,
            (_, _, 1) => WFCConstraintNeighbor::Front,
            (_, _, -1) => WFCConstraintNeighbor::Back,
            _ => panic!("Invalid neighbor"),
        }
    }
}

#[derive(Clone, Eq, PartialEq)]
enum WFCTileState {
    Open(WFCTileSet),
    Collapsed(Option<WithWFCType<WFCTile>>),
}

#[derive(Debug)]
enum WFCTileStateReduceError {
    NoConstraintsForOther,
    NoConstraintsForNeighbor,
    AlreadyCollapsed,
}

impl WFCTileState {
    pub fn reduce(
        &mut self,
        neighbor: WFCConstraintNeighbor,
        other: &Self,
        constraints: &WFCConstraints,
    ) -> Result<(), WFCTileStateReduceError> {
        let Some(mut subset) = constraints.get_subset(other) else {
            return Err(WFCTileStateReduceError::NoConstraintsForOther);
        };

        let Some(new_tile_set) = subset
            .0
            .iter_mut()
            .flat_map(|constraint| {
                constraint
                    .neighbors
                    .0
                    .get_mut(&neighbor)
                    .and_then(|tile_set| {
                        if tile_set.contains(self) {
                            return Some(tile_set);
                        }
                        None
                    })
            })
            .reduce(|acc, tile_set| {
                for (type_id, settings) in tile_set.iter() {
                    let Some(current_settings) = acc.0.get_mut(type_id) else {
                        acc.0.insert(type_id.clone(), settings.clone());
                        continue;
                    };

                    current_settings.merge(settings);
                }

                acc
            })
        else {
            return Err(WFCTileStateReduceError::NoConstraintsForNeighbor);
        };

        let WFCTileState::Open(tile_set) = self else {
            return Err(WFCTileStateReduceError::AlreadyCollapsed);
        };

        *tile_set = new_tile_set.clone();
        Ok(())
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
struct WithWFCType<T: Clone + Eq + PartialEq + Debug>(String, T);

#[derive(Clone, Eq, PartialEq, Deref)]
struct WFCTileSet(HashMap<String, WFCPossibleTileSettings>);

impl WFCTileSet {
    pub fn collapse(&self, rng: &mut ThreadRng) -> Option<WithWFCType<WFCTile>> {
        if self.0.is_empty() {
            return None;
        }

        let mut items = self.0.iter().collect::<Vec<_>>();
        items.shuffle(rng);

        let (id, value) = items.first().unwrap();

        Some(WithWFCType(id.clone().clone(), value.collapse(rng)))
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
            },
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

#[derive(Clone, Eq, PartialEq)]
struct WFCPossibleTileSettings {
    fill: WFCTileFill,
    transform: WFCPossibleTileTransforms,
}

impl WFCPossibleTileSettings {
    pub fn merge(&mut self, other: &Self) {
        for (axis, transform_settings) in other.transform.0.iter() {
            let Some(current_transform_settings) = self.transform.0.get_mut(axis) else {
                self.transform.0.insert(axis.clone(), transform_settings.clone());
                continue;
            };

            current_transform_settings.merge(transform_settings)
        }
    }
}

#[derive(Clone, Eq, PartialEq, Deref)]
struct WFCPossibleTileTransforms(HashMap<WFCTileTransformAxis, WFCPossibleTileTransformSettings>);

impl Default for WFCPossibleTileTransforms {
    fn default() -> Self {
        Self(HashMap::from([(
            WFCTileTransformAxis::default(),
            WFCPossibleTileTransformSettings::default(),
        )]))
    }
}

impl WFCPossibleTileSettings {
    pub fn collapse(&self, rng: &mut ThreadRng) -> WFCTile {
        let mut items = self.transform.clone().0.into_iter().collect::<Vec<_>>();
        items.shuffle(rng);
        let slice = random_range(0..items.len());

        let slice: &mut [(WFCTileTransformAxis, WFCPossibleTileTransformSettings)] =
            &mut items[0..slice];
        let transform = slice
            .iter()
            .map(|item| (item.0.clone(), item.1.collapse(rng)))
            .collect::<HashMap<WFCTileTransformAxis, WFCTileTransform>>();

        WFCTile {
            fill: self.fill.clone(),
            transform,
        }
    }

    fn apply_transforms(&self) -> HashSet<WFCTileFill> {
        let mut fills: HashSet<WFCTileFill> = HashSet::new();
        for (axis, transform_settings) in self.transform.iter() {
            let transforms = transform_settings.to_tile_transforms();
            for fill in fills.clone().iter() {
                for transform in transforms.iter() {
                    fills.insert(fill.apply_transform(axis, transform));
                }
            }
            for transform in transforms.iter() {
                fills.insert(self.fill.apply_transform(axis, transform));
            }
        }

        fills
    }
}

impl Contains<Self> for WFCPossibleTileSettings {
    fn contains(&self, other: &Self) -> bool {
        let fills = self.apply_transforms();
        let other_fills = other.apply_transforms();
        return other_fills.iter().all(|fill| fills.contains(fill));
    }
}

impl Contains<WFCTile> for WFCPossibleTileSettings {
    fn contains(&self, other: &WFCTile) -> bool {
        let fills = self.apply_transforms();
        return fills.contains(&other.fill.apply_transforms(&other.transform));
    }
}

#[derive(Clone, Eq, PartialEq)]
struct WFCPossibleTileTransformSettings {
    mirrorable: bool,
    rotations: HashSet<WFCTileRotation>,
}

impl Default for WFCPossibleTileTransformSettings {
    fn default() -> Self {
        Self {
            mirrorable: false,
            rotations: HashSet::from([WFCTileRotation::default()]),
        }
    }
}

impl WFCPossibleTileTransformSettings {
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

#[derive(Clone, Eq, PartialEq, Debug)]
struct WFCTile {
    transform: HashMap<WFCTileTransformAxis, WFCTileTransform>,
    fill: WFCTileFill,
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug)]
struct WFCTileFill {
    top: bool,
    bottom: bool,
    left: bool,
    right: bool,
    front: bool,
    back: bool,
    center: bool,
}

impl WFCTileFill {
    pub fn apply_transforms(
        &self,
        transforms: &HashMap<WFCTileTransformAxis, WFCTileTransform>,
    ) -> Self {
        let mut fill = *self;
        for (axis, transform) in transforms.iter() {
            fill = fill.apply_transform(axis, transform);
        }

        fill
    }
    pub fn apply_transform(
        &self,
        axis: &WFCTileTransformAxis,
        transform: &WFCTileTransform,
    ) -> Self {
        match axis {
            WFCTileTransformAxis::Z => {
                let mirrored = Self {
                    front: transform.mirrored && self.back || self.front,
                    back: transform.mirrored && self.front || self.back,
                    ..self.clone()
                };

                match transform.rotation {
                    WFCTileRotation::Deg0 => mirrored,
                    WFCTileRotation::Deg90 => Self {
                        top: mirrored.left,
                        right: mirrored.top,
                        bottom: mirrored.right,
                        left: mirrored.bottom,
                        ..self.clone()
                    },
                    WFCTileRotation::Deg180 => Self {
                        top: mirrored.bottom,
                        right: mirrored.left,
                        bottom: mirrored.top,
                        left: mirrored.right,
                        ..self.clone()
                    },
                    WFCTileRotation::Deg270 => Self {
                        top: mirrored.right,
                        right: mirrored.bottom,
                        bottom: mirrored.left,
                        left: mirrored.top,
                        ..self.clone()
                    },
                }
            }
            WFCTileTransformAxis::Y => {
                let mirrored = Self {
                    top: transform.mirrored && self.bottom || self.top,
                    bottom: transform.mirrored && self.top || self.bottom,
                    ..self.clone()
                };

                match transform.rotation {
                    WFCTileRotation::Deg0 => mirrored,
                    WFCTileRotation::Deg90 => Self {
                        front: mirrored.left,
                        right: mirrored.front,
                        back: mirrored.right,
                        left: mirrored.back,
                        ..self.clone()
                    },
                    WFCTileRotation::Deg180 => Self {
                        front: mirrored.back,
                        right: mirrored.left,
                        back: mirrored.front,
                        left: mirrored.right,
                        ..self.clone()
                    },
                    WFCTileRotation::Deg270 => Self {
                        front: mirrored.right,
                        right: mirrored.back,
                        back: mirrored.left,
                        left: mirrored.front,
                        ..self.clone()
                    },
                }
            }
            WFCTileTransformAxis::X => {
                let mirrored = Self {
                    left: transform.mirrored && self.right || self.left,
                    right: transform.mirrored && self.left || self.right,
                    ..self.clone()
                };

                match transform.rotation {
                    WFCTileRotation::Deg0 => mirrored,
                    WFCTileRotation::Deg90 => Self {
                        front: mirrored.top,
                        bottom: mirrored.front,
                        back: mirrored.bottom,
                        top: mirrored.back,
                        ..self.clone()
                    },
                    WFCTileRotation::Deg180 => Self {
                        front: mirrored.back,
                        bottom: mirrored.top,
                        back: mirrored.front,
                        top: mirrored.bottom,
                        ..self.clone()
                    },
                    WFCTileRotation::Deg270 => Self {
                        front: mirrored.bottom,
                        bottom: mirrored.back,
                        back: mirrored.top,
                        top: mirrored.front,
                        ..self.clone()
                    },
                }
            }
        }
    }
}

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
                WFCPossibleTileSettings {
                    fill: WFCTileFill {
                        top: true,
                        bottom: true,
                        left: true,
                        right: true,
                        front: true,
                        back: true,
                        center: true,
                    },
                    transform: WFCPossibleTileTransforms::default(),
                },
            )])),
            WFCConstraints(vec![WFCConstraint {
                type_id: "Test".to_string(),
                neighbors: WFCConstraintNeighbors(HashMap::default()),
                settings: WFCPossibleTileSettings {
                    fill: WFCTileFill {
                        top: true,
                        bottom: true,
                        left: true,
                        right: true,
                        front: true,
                        back: true,
                        center: true,
                    },
                    transform: WFCPossibleTileTransforms::default(),
                },
            }]),
        );

        println!("{:?}", world.collapse())
    }
}
