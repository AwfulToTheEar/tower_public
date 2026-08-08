use crate::wfc::constraint::{WFCConstraint, WFCConstraintNeighbors, WFCConstraints};
use crate::wfc::input::{WFCInput, WFCInputTile};
use crate::wfc::neighbors::{WFCConstraintNeighbor2DCross, WFCConstraintNeighbor3DCross};
use crate::wfc::possible_tile::WFCPossibleTile;
use crate::wfc::prelude::WFCTile;
use crate::wfc::tile::WithWFCType;
use crate::wfc::tile_set::WFCTileSet;
use crate::wfc::tile_transform::{WFCTileTransformAxis3D, WFCTileTransformAxisZ};
use crate::wfc::traits::WFCWorldBounds;
use crate::wfc::world::WFCWorld;
use bevy::math::{IVec2, IVec3, UVec2, UVec3};
use std::collections::HashMap;

#[test]
fn test_wfc_2d() {
    let mut world: WFCWorld<UVec2, WFCConstraintNeighbor2DCross, IVec2, WFCTileTransformAxisZ> =
        WFCWorld::new(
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
    let mut world: WFCWorld<UVec3, WFCConstraintNeighbor3DCross, IVec3, WFCTileTransformAxis3D> =
        WFCWorld::new(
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
                        ),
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
fn test_wfc_input() {
    /*let input = WFCInput::<UVec2, WFCTileTransformAxisZ> {
        bounds: UVec2::ONE * 5,
        tiles: vec![
            WFCInputTile::Anything,
            WFCInputTile::Anything,
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
            WFCInputTile::Anything,
            WFCInputTile::Anything,
            WFCInputTile::Anything,
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
            WFCInputTile::Tile(WithWFCType("White".to_string(), WFCTile::default())),
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
            WFCInputTile::Anything,
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
            WFCInputTile::Tile(WithWFCType("White".to_string(), WFCTile::default())),
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
            WFCInputTile::Tile(WithWFCType("White".to_string(), WFCTile::default())),
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
            WFCInputTile::Anything,
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
            WFCInputTile::Tile(WithWFCType("White".to_string(), WFCTile::default())),
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
            WFCInputTile::Anything,
            WFCInputTile::Anything,
            WFCInputTile::Anything,
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
            WFCInputTile::Anything,
            WFCInputTile::Anything,
        ]
    };*/
    let input = WFCInput::<UVec2, WFCTileTransformAxisZ>::new::<IVec2>(HashMap::from([
        (
            UVec2::new(2, 0),
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
        ),
        (
            UVec2::new(1, 1),
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
        ),
        (
            UVec2::new(2, 1),
            WFCInputTile::Tile(WithWFCType("White".to_string(), WFCTile::default())),
        ),
        (
            UVec2::new(3, 1),
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
        ),
        (
            UVec2::new(0, 2),
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
        ),
        (
            UVec2::new(1, 2),
            WFCInputTile::Tile(WithWFCType("White".to_string(), WFCTile::default())),
        ),
        (
            UVec2::new(2, 2),
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
        ),
        (
            UVec2::new(3, 2),
            WFCInputTile::Tile(WithWFCType("White".to_string(), WFCTile::default())),
        ),
        (
            UVec2::new(4, 2),
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
        ),
        (
            UVec2::new(1, 3),
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
        ),
        (
            UVec2::new(2, 3),
            WFCInputTile::Tile(WithWFCType("White".to_string(), WFCTile::default())),
        ),
        (
            UVec2::new(3, 3),
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
        ),
        (
            UVec2::new(2, 4),
            WFCInputTile::Tile(WithWFCType("Black".to_string(), WFCTile::default())),
        ),
    ]));

    let mut world: WFCWorld<UVec2, WFCConstraintNeighbor2DCross, IVec2, WFCTileTransformAxisZ> =
        WFCWorld::new(
            UVec2::ONE * 5,
            WFCTileSet(HashMap::from([
                ("Black".to_string(), WFCPossibleTile::default()),
                ("White".to_string(), WFCPossibleTile::default()),
            ])),
            input.get_constraints::<_, IVec2>(),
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
