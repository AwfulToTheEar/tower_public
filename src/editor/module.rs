use std::default::Default;
use bevy::prelude::*;
use wfc::prelude::{WFCInputTile, WFCPossibleTile, WFCTile, WFCTileTransformAxis3D, WithWFCType};

#[derive(Component, Clone, Default)]
pub struct Cell;

#[derive(Clone, serde::Deserialize)]
pub enum Module {
    Tile(WithWFCType<WFCTile<WFCTileTransformAxis3D>>),
    PossibleTile(WithWFCType<WFCPossibleTile<WFCTileTransformAxis3D>>),
}

impl Default for Module {
    fn default() -> Self {
        Self::Tile(WithWFCType("default".to_string(), WFCTile::default()))
    }
}

impl Into<WFCInputTile<WFCTileTransformAxis3D>> for Vec<Module> {
    fn into(self) -> WFCInputTile<WFCTileTransformAxis3D> {
        todo!()
    }
}