use crate::wfc::neighbors::{
    WFCConstraintNeighbor3DCube, WFCConstraintNeighbor3DCubeX, WFCConstraintNeighbor3DCubeY,
    WFCConstraintNeighbor3DCubeZ,
};
use avian3d::parry::glamx::{IVec2, IVec3, UVec2, UVec3};
use enum_iterator::{Sequence, all};
use std::fmt::Debug;
use std::hash::Hash;

pub trait WFCWorldBounds {
    fn containing_bounds(&self, other: Self) -> Self;
    fn extend(&self) -> Self;
    fn length(&self) -> usize;
    fn get_position(&self, index: usize) -> Self;
}

pub trait WFCTilePosition<B: WFCWorldBounds> {
    fn get_index(&self, bounds: &B) -> Option<usize>;
    fn from_world_bounds(bounds: B) -> Self;
}

pub trait WFCNeighbors<B: WFCWorldBounds, N: Clone + Eq + Hash + Debug> {
    fn get_neighbors(&self, bounds: &B) -> Vec<(Option<usize>, N)>;
}

impl WFCWorldBounds for UVec3 {
    fn containing_bounds(&self, other: Self) -> Self {
        Self::new(
            self.x.max(other.x),
            self.y.max(other.y),
            self.z.max(other.z),
        )
    }
    fn extend(&self) -> Self {
        self + UVec3::ONE
    }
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
    fn containing_bounds(&self, other: Self) -> Self {
        Self::new(self.x.max(other.x), self.y.max(other.y))
    }
    fn extend(&self) -> Self {
        self + UVec2::ONE
    }
    fn length(&self) -> usize {
        (self.x * self.y) as usize
    }

    fn get_position(&self, index: usize) -> Self {
        Self::new(index as u32 / self.y, index as u32 % self.y)
    }
}

impl WFCTilePosition<UVec3> for IVec3 {
    fn get_index(&self, bounds: &UVec3) -> Option<usize> {
        if self.x < 0
            || self.x >= bounds.x as i32
            || self.y < 0
            || self.y >= bounds.y as i32
            || self.z < 0
            || self.z >= bounds.z as i32
        {
            return None;
        }

        return Some(
            (self.x as u32 * bounds.y * bounds.z + self.y as u32 * bounds.z + self.z as u32)
                as usize,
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
            neighbors.push(((self.clone() + offset).get_index(bounds), neighbor));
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

                    neighbors.push(((self + offset).get_index(bounds), neighbor));
                }
            }
        }

        neighbors
    }
}

impl WFCTilePosition<UVec2> for IVec2 {
    fn get_index(&self, bounds: &UVec2) -> Option<usize> {
        if self.x < 0 || self.x >= bounds.x as i32 || self.y < 0 || self.y >= bounds.y as i32 {
            return None;
        }

        return Some((self.x as u32 * bounds.y + self.y as u32) as usize);
    }

    fn from_world_bounds(bounds: UVec2) -> Self {
        Self::new(bounds.x as i32, bounds.y as i32)
    }
}
