//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::core::position::Position;
use crate::ripper::test_support::base_registry;

use crate::ripper::world::level::Level;

use crate::ripper::world::spatial::collision::{
    terrain_obstructions,
    TerrainObstruction,
    TerrainCollisionError,
};

//-----------------------------------------------------
// Test fixture
//-----------------------------------------------------

fn obstruction_test_level() -> Level {
    Level::from_layout(
        ".#..\n.##.\n....",
        Arc::new(base_registry()),
    )
    .unwrap()
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn enumerates_all_terrain_obstructions() {
    let level = obstruction_test_level();

    let a = Position::new(0, 1);
    let b = Position::new(1, 1);
    let c = Position::new(1, 2);

    let wall_id = *level.terrain().get(a).unwrap();

    let candidate = [
        Position::new(0, 0),
        a,
        b,
        c,
        Position::new(2, 0),
    ];

    let obstructions = terrain_obstructions(
        &candidate,
        &level,
    )
    .unwrap();

    assert_eq!(
        obstructions,
        vec![
            TerrainObstruction {
                position: a,
                def_id: wall_id,
            },
            TerrainObstruction {
                position: b,
                def_id: wall_id,
            },
            TerrainObstruction {
                position: c,
                def_id: wall_id,
            },
        ]
    );
}

#[test]
fn walkable_terrain_produces_no_obstructions() {
    let level = obstruction_test_level();

    let candidate = [
        Position::new(0, 0),
        Position::new(0, 2),
        Position::new(2, 3),
    ];

    assert!(
        terrain_obstructions(&candidate, &level)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn empty_footprint_produces_no_obstructions() {
    let level = obstruction_test_level();

    assert!(
        terrain_obstructions(&[], &level)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn terrain_obstructions_preserve_candidate_order() {
    let level = obstruction_test_level();

    let a = Position::new(1, 2);
    let b = Position::new(0, 1);

    let obstructions = terrain_obstructions(
        &[a, b, a],
        &level,
    )
    .unwrap();

    let positions: Vec<Position> = obstructions
        .iter()
        .map(|obstruction| obstruction.position)
        .collect();

    assert_eq!(positions, vec![a, b, a]);
}

#[test]
fn invalid_position_returns_error_after_obstruction() {
    let level = obstruction_test_level();

    let invalid = Position::new(0, 4);

    let candidate = [
        Position::new(0, 1),
        invalid,
    ];

    assert!(matches!(
        terrain_obstructions(&candidate, &level),
        Err(
            TerrainCollisionError::PositionOutOfBounds {
                position
            }
        ) if position == invalid
    ));
}