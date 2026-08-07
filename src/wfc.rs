use bevy::prelude::*;
use enum_iterator::{Sequence, all};
use rand::prelude::{SliceRandom, ThreadRng};
use rand::{random_range, rng};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::hash::Hash;
use std::marker::{Destruct, PhantomData};

pub fn plugin(app: &mut App) {}

trait Contains<T> {
    fn contains(&self, other: &T) -> bool;
}

trait WFCWorldBounds {
    fn length(&self) -> usize;
    fn get_position(&self, index: usize) -> Self;
}

trait WFCTilePosition<B: WFCWorldBounds> {
    fn get_index(&self, position: Self, bounds: &B) -> Option<usize>;
    fn from_world_bounds(bounds: B) -> Self;
}

trait WFCNeighbors<B: WFCWorldBounds, N: Clone + Eq + Hash + Debug> {
    fn get_neighbors(&self, bounds: &B) -> Vec<(Option<usize>, N)>;
}

impl WFCWorldBounds for UVec3 {
    fn length(&self) -> usize {
        (self.x * self.y * self.z) as usize
    }

    fn get_position(&self, index: usize) -> Self {
        Self::new(
            index as u32 / (self.y * self.z),
            index as u32 % (self.y * self.z) / self.z,
            index as u32 % (self.y * self.z) % self.z,
        )
    }
}

impl WFCWorldBounds for UVec2 {
    fn length(&self) -> usize {
        (self.x * self.y) as usize
    }

    fn get_position(&self, index: usize) -> Self {
        Self::new(index as u32 / self.y, index as u32 % self.y)
    }
}

impl WFCTilePosition<UVec3> for IVec3 {
    fn get_index(&self, position: Self, bounds: &UVec3) -> Option<usize> {
        if position.x < 0
            || position.x >= bounds.x as i32
            || position.y < 0
            || position.y >= bounds.y as i32
            || position.z < 0
            || position.z >= bounds.z as i32
        {
            return None;
        }

        return Some(
            (position.x as u32 * bounds.y * bounds.z
                + position.y as u32 * bounds.z
                + position.z as u32) as usize,
        );
    }

    fn from_world_bounds(bounds: UVec3) -> Self {
        Self::new(bounds.x as i32, bounds.y as i32, bounds.z as i32)
    }
}

impl<B, N, T> WFCNeighbors<B, N> for T
where
    B: WFCWorldBounds,
    N: Copy + Clone + Eq + Hash + Debug + Into<T> + Sequence,
    T: WFCTilePosition<B> + Clone + std::ops::Add<T, Output = T>,
{
    fn get_neighbors(&self, bounds: &B) -> Vec<(Option<usize>, N)> {
        let mut neighbors = Vec::new();
        for neighbor in all::<N>() {
            let offset: Self = neighbor.into();
            neighbors.push((self.get_index(self.clone() + offset, bounds), neighbor));
        }

        neighbors
    }
}

impl WFCNeighbors<UVec3, WFCConstraintNeighbor3DCube> for IVec3 {
    fn get_neighbors(&self, bounds: &UVec3) -> Vec<(Option<usize>, WFCConstraintNeighbor3DCube)> {
        let mut neighbors = Vec::new();

        for x in all::<WFCConstraintNeighbor3DCubeX>() {
            for y in all::<WFCConstraintNeighbor3DCubeY>() {
                for z in all::<WFCConstraintNeighbor3DCubeZ>() {
                    let neighbor = WFCConstraintNeighbor3DCube(x, y, z);

                    if neighbor == WFCConstraintNeighbor3DCube::CENTER {
                        continue;
                    }

                    let offset: Self = neighbor.into();

                    neighbors.push((self.get_index(self + offset, bounds), neighbor));
                }
            }
        }

        neighbors
    }
}

impl WFCTilePosition<UVec2> for IVec2 {
    fn get_index(&self, position: Self, bounds: &UVec2) -> Option<usize> {
        if position.x < 0
            || position.x >= bounds.x as i32
            || position.y < 0
            || position.y >= bounds.y as i32
        {
            return None;
        }

        return Some((position.x as u32 * bounds.y + position.y as u32) as usize);
    }

    fn from_world_bounds(bounds: UVec2) -> Self {
        Self::new(bounds.x as i32, bounds.y as i32)
    }
}

struct WFCWorld<B, N: Clone + Eq + Hash + Debug, T, A: Clone + Eq + Hash + Debug> {
    phantom: PhantomData<(N, T)>,
    rng: ThreadRng,
    bounds: B,
    tile_set: WFCTileSet<A>,
    constraints: WFCConstraints<N, A>,
    data: Vec<WFCTileState<A>>,
}

#[derive(Debug)]
enum WFCWorldCollapseError<N: Clone + Eq + Hash + Debug, A: Clone + Eq + Hash + Debug> {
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
    ) -> Result<Vec<Option<WithWFCType<WFCTile<A>>>>, WFCWorldCollapseError<N, A>> {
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

#[derive(Debug, Clone)]
struct WFCConstraints<N: Eq + Hash, A: Eq + Hash>(Vec<WFCConstraint<N, A>>);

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
struct WFCConstraint<N: Eq + Hash, A: Eq + Hash> {
    type_id: String,
    tile: WFCPossibleTile<A>,
    neighbors: WFCConstraintNeighbors<N, A>,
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

#[derive(Clone, Eq, PartialEq, Deref, Debug, Default)]
struct WFCConstraintNeighbors<N: Eq + Hash, A: Eq + Hash>(HashMap<N, Option<WFCTileSet<A>>>);

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Sequence)]
enum WFCConstraintNeighbor3DCross {
    Top,
    Bottom,
    Left,
    Right,
    Front,
    Back,
}

impl Into<IVec3> for WFCConstraintNeighbor3DCross {
    fn into(self) -> IVec3 {
        match self {
            WFCConstraintNeighbor3DCross::Top => IVec3::Y,
            WFCConstraintNeighbor3DCross::Bottom => -IVec3::Y,
            WFCConstraintNeighbor3DCross::Left => -IVec3::X,
            WFCConstraintNeighbor3DCross::Right => IVec3::X,
            WFCConstraintNeighbor3DCross::Front => IVec3::Z,
            WFCConstraintNeighbor3DCross::Back => -IVec3::Z,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug)]
struct WFCConstraintNeighbor3DCube(
    WFCConstraintNeighbor3DCubeX,
    WFCConstraintNeighbor3DCubeY,
    WFCConstraintNeighbor3DCubeZ,
);

impl Into<IVec3> for WFCConstraintNeighbor3DCube {
    fn into(self) -> IVec3 {
        IVec3::new(self.0.into(), self.1.into(), self.2.into())
    }
}

impl WFCConstraintNeighbor3DCube {
    const CENTER: Self = Self(
        WFCConstraintNeighbor3DCubeX::Center,
        WFCConstraintNeighbor3DCubeY::Center,
        WFCConstraintNeighbor3DCubeZ::Center,
    );

    pub fn new(
        x: WFCConstraintNeighbor3DCubeX,
        y: WFCConstraintNeighbor3DCubeY,
        z: WFCConstraintNeighbor3DCubeZ,
    ) -> Self {
        let new = Self(x, y, z);

        if new == Self::CENTER {
            panic!("Center is not a neighbor");
        }

        new
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Sequence)]
enum WFCConstraintNeighbor3DCubeX {
    Left,
    Center,
    Right,
}

impl Into<i32> for WFCConstraintNeighbor3DCubeX {
    fn into(self) -> i32 {
        match self {
            WFCConstraintNeighbor3DCubeX::Left => -1,
            WFCConstraintNeighbor3DCubeX::Center => 0,
            WFCConstraintNeighbor3DCubeX::Right => 1,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Sequence)]
enum WFCConstraintNeighbor3DCubeY {
    Top,
    Center,
    Bottom,
}

impl Into<i32> for WFCConstraintNeighbor3DCubeY {
    fn into(self) -> i32 {
        match self {
            WFCConstraintNeighbor3DCubeY::Top => 1,
            WFCConstraintNeighbor3DCubeY::Center => 0,
            WFCConstraintNeighbor3DCubeY::Bottom => -1,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Sequence)]
enum WFCConstraintNeighbor3DCubeZ {
    Front,
    Center,
    Back,
}

impl Into<i32> for WFCConstraintNeighbor3DCubeZ {
    fn into(self) -> i32 {
        match self {
            WFCConstraintNeighbor3DCubeZ::Front => -1,
            WFCConstraintNeighbor3DCubeZ::Center => 0,
            WFCConstraintNeighbor3DCubeZ::Back => 1,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Sequence)]
enum WFCConstraintNeighbor2DCross {
    Top,
    Bottom,
    Left,
    Right,
}

impl Into<IVec2> for WFCConstraintNeighbor2DCross {
    fn into(self) -> IVec2 {
        match self {
            WFCConstraintNeighbor2DCross::Top => IVec2::Y,
            WFCConstraintNeighbor2DCross::Bottom => -IVec2::Y,
            WFCConstraintNeighbor2DCross::Left => -IVec2::X,
            WFCConstraintNeighbor2DCross::Right => IVec2::X,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Sequence)]
enum WFCConstraintNeighbor2DSquare {
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Into<IVec2> for WFCConstraintNeighbor2DSquare {
    fn into(self) -> IVec2 {
        match self {
            WFCConstraintNeighbor2DSquare::Top => IVec2::Y,
            WFCConstraintNeighbor2DSquare::Bottom => -IVec2::Y,
            WFCConstraintNeighbor2DSquare::Left => -IVec2::X,
            WFCConstraintNeighbor2DSquare::Right => IVec2::X,
            WFCConstraintNeighbor2DSquare::TopLeft => IVec2::Y - IVec2::X,
            WFCConstraintNeighbor2DSquare::TopRight => IVec2::Y + IVec2::X,
            WFCConstraintNeighbor2DSquare::BottomLeft => -IVec2::Y - IVec2::X,
            WFCConstraintNeighbor2DSquare::BottomRight => -IVec2::Y + IVec2::X,
        }
    }
}

#[derive(Component, Clone, Eq, PartialEq, Debug)]
enum WFCTileState<A: Clone + Eq + PartialEq + Debug + Hash> {
    Open(WFCTileSet<A>),
    Collapsed(Option<WithWFCType<WFCTile<A>>>),
}

#[derive(Debug)]
enum WFCTileStateReduceError<N: Clone + Eq + Hash + Debug, A: Clone + Eq + Hash + Debug> {
    NoConstraintsForOther(WFCConstraints<N, A>, WFCTileState<A>),
    AlreadyCollapsed,
}

impl<A: Clone + Eq + Hash + Debug> WFCTileState<A> {
    pub fn reduce<N: Clone + Eq + Hash + Debug>(
        &mut self,
        neighbor: N,
        other: &Self,
        constraints: &WFCConstraints<N, A>,
    ) -> Result<(), WFCTileStateReduceError<N, A>> {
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
struct WFCTileSet<A: Eq + Hash>(HashMap<String, WFCPossibleTile<A>>);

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

#[derive(Clone, Eq, PartialEq, Debug)]
struct WFCPossibleTile<A: Eq + Hash>(HashMap<A, WFCPossibleTileTransform>);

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
struct WFCTile<A: Eq + Hash>(HashMap<A, WFCTileTransform>);

#[derive(Clone, Copy, Eq, PartialEq, Hash, Default, Debug)]
struct WFCTileTransform {
    mirrored: bool,
    rotation: WFCTileRotation,
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Default)]
enum WFCTileTransformAxis3D {
    #[default]
    X,
    Y,
    Z,
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Default)]
struct WFCTileTransformAxisZ;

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
    fn test_wfc_2d() {
        let mut world: WFCWorld<
            UVec2,
            WFCConstraintNeighbor2DCross,
            IVec2,
            WFCTileTransformAxisZ,
        > = WFCWorld::new(
            UVec2::ONE * 3,
            WFCTileSet(HashMap::from([
                ("Black".to_string(), WFCPossibleTile::default()),
                ("White".to_string(), WFCPossibleTile::default()),
            ])),
            WFCConstraints(vec![
                WFCConstraint {
                    type_id: "Black".to_string(),
                    neighbors: WFCConstraintNeighbors(HashMap::from([
                        (
                            WFCConstraintNeighbor2DCross::Top,
                            Some(WFCTileSet(HashMap::from([(
                                "White".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor2DCross::Bottom,
                            Some(WFCTileSet(HashMap::from([(
                                "White".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor2DCross::Left,
                            Some(WFCTileSet(HashMap::from([(
                                "White".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor2DCross::Right,
                            Some(WFCTileSet(HashMap::from([(
                                "White".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                    ])),
                    tile: WFCPossibleTile::default(),
                },
                WFCConstraint {
                    type_id: "White".to_string(),
                    neighbors: WFCConstraintNeighbors(HashMap::from([
                        (
                            WFCConstraintNeighbor2DCross::Top,
                            Some(WFCTileSet(HashMap::from([(
                                "Black".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor2DCross::Bottom,
                            Some(WFCTileSet(HashMap::from([(
                                "Black".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor2DCross::Left,
                            Some(WFCTileSet(HashMap::from([(
                                "Black".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor2DCross::Right,
                            Some(WFCTileSet(HashMap::from([(
                                "Black".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                    ])),
                    tile: WFCPossibleTile::default(),
                },
            ]),
        );

        let collapsed_world = world.collapse();

        assert!(collapsed_world.is_ok());

        let tiles_with_positions = collapsed_world.map(|tiles| {
            tiles
                .iter()
                .enumerate()
                .map(|(index, tile)| (world.bounds.get_position(index), tile.clone()))
                .collect::<Vec<_>>()
        });

        println!("{:?}", tiles_with_positions);
    }

    #[test]
    fn test_wfc_3d() {
        let mut world: WFCWorld<
            UVec3,
            WFCConstraintNeighbor3DCross,
            IVec3,
            WFCTileTransformAxis3D,
        > = WFCWorld::new(
            UVec3::ONE * 3,
            WFCTileSet(HashMap::from([
                ("Black".to_string(), WFCPossibleTile::default()),
                ("White".to_string(), WFCPossibleTile::default()),
            ])),
            WFCConstraints(vec![
                WFCConstraint {
                    type_id: "Black".to_string(),
                    neighbors: WFCConstraintNeighbors(HashMap::from([
                        (
                            WFCConstraintNeighbor3DCross::Top,
                            Some(WFCTileSet(HashMap::from([(
                                "White".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor3DCross::Bottom,
                            Some(WFCTileSet(HashMap::from([(
                                "White".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor3DCross::Left,
                            Some(WFCTileSet(HashMap::from([(
                                "White".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor3DCross::Right,
                            Some(WFCTileSet(HashMap::from([(
                                "White".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor3DCross::Front,
                            Some(WFCTileSet(HashMap::from([(
                                "White".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor3DCross::Back,
                            Some(WFCTileSet(HashMap::from([(
                                "White".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        )
                    ])),
                    tile: WFCPossibleTile::default(),
                },
                WFCConstraint {
                    type_id: "White".to_string(),
                    neighbors: WFCConstraintNeighbors(HashMap::from([
                        (
                            WFCConstraintNeighbor3DCross::Top,
                            Some(WFCTileSet(HashMap::from([(
                                "Black".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor3DCross::Bottom,
                            Some(WFCTileSet(HashMap::from([(
                                "Black".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor3DCross::Left,
                            Some(WFCTileSet(HashMap::from([(
                                "Black".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor3DCross::Right,
                            Some(WFCTileSet(HashMap::from([(
                                "Black".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor3DCross::Front,
                            Some(WFCTileSet(HashMap::from([(
                                "Black".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        ),
                        (
                            WFCConstraintNeighbor3DCross::Back,
                            Some(WFCTileSet(HashMap::from([(
                                "Black".to_string(),
                                WFCPossibleTile::default(),
                            )]))),
                        )
                    ])),
                    tile: WFCPossibleTile::default(),
                },
            ]),
        );

        let collapsed_world = world.collapse();

        assert!(collapsed_world.is_ok());

        let tiles_with_positions = collapsed_world.map(|tiles| {
            tiles
                .iter()
                .enumerate()
                .map(|(index, tile)| (world.bounds.get_position(index), tile.clone()))
                .collect::<Vec<_>>()
        });

        println!("{:?}", tiles_with_positions);
    }
}
