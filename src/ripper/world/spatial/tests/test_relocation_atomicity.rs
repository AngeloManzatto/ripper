//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::position::Position;

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::EntityId;

use crate::ripper::world::world::{
    World,
    RelocationError,
    PlacementError,
};

use crate::ripper::world::spatial::index::
    build_solid_index;

use super::fixture::{
    overlap_test_world,
    spawn_overlap_entity,
};

//-----------------------------------------------------
// Atomicity helper
//-----------------------------------------------------

/// Attempts a relocation that must fail and verifies
/// that the authoritative locations and derived spatial
/// index remain unchanged.
fn assert_rejected_relocation(
    world: &mut World,
    entity_id: EntityId,
    destination: Location,
) -> RelocationError {
    let before_index = build_solid_index(world).unwrap();

    let before_locations: Vec<_> = world
        .query::<Location>()
        .map(|(id, location)| (id, *location))
        .collect();

    let before_entity_count = world.entity_count();
    let before_level_count = world.level_count();

    let error = world
        .relocate_entity(entity_id, destination)
        .unwrap_err();

    let after_locations: Vec<_> = world
        .query::<Location>()
        .map(|(id, location)| (id, *location))
        .collect();

    assert_eq!(world.entity_count(), before_entity_count);
    assert_eq!(world.level_count(), before_level_count);

    assert_eq!(
        before_locations,
        after_locations
    );

    assert_eq!(
        world.location_count(),
        before_locations.len()
    );

    assert_eq!(
        world.solid_index(),
        &before_index
    );

    assert_eq!(
        build_solid_index(world).unwrap(),
        before_index
    );

    error
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn relocation_rejects_out_of_bounds_anchor_atomically() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    let position = Position::new(0, 4);

    let error = assert_rejected_relocation(
        &mut world,
        entity,
        Location::new(level, position),
    );

    assert!(matches!(
        error,
        RelocationError::InvalidPlacement(
            PlacementError::PositionOutOfBounds {
                level_id,
                position: rejected,
            }
        ) if level_id == level
            && rejected == position
    ));
}

#[test]
fn relocation_rejects_invalid_footprint_atomically() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    let error = assert_rejected_relocation(
        &mut world,
        entity,
        Location::new(level, Position::new(0, 3)),
    );

    assert!(matches!(
        error,
        RelocationError::InvalidPlacement(
            PlacementError::FootprintOutOfBounds {
                level_id,
                position,
            }
        ) if level_id == level
            && position == Position::new(0, 4)
    ));
}

#[test]
fn relocation_rejects_foreign_level_atomically() {
    let (mut world, level, _) = overlap_test_world();

    let (_foreign_world, foreign_level, _) =
        overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    let error = assert_rejected_relocation(
        &mut world,
        entity,
        Location::new(
            foreign_level,
            Position::new(0, 0),
        ),
    );

    assert!(matches!(
        error,
        RelocationError::InvalidPlacement(
            PlacementError::UnknownLevel(id)
        ) if id == foreign_level
    ));
}

#[test]
fn relocation_rejects_foreign_entity_atomically() {
    let (mut world, level, _) = overlap_test_world();

    let (mut foreign_world, foreign_level, _) =
        overlap_test_world();

    spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    let foreign_entity = spawn_overlap_entity(
        &mut foreign_world,
        foreign_level,
        Position::new(0, 0),
        "test:solid",
    );

    let error = assert_rejected_relocation(
        &mut world,
        foreign_entity,
        Location::new(level, Position::new(1, 0)),
    );

    assert!(matches!(
        error,
        RelocationError::UnknownEntity(id)
            if id == foreign_entity
    ));
}

#[test]
fn relocation_rejects_removed_entity_atomically() {
    let (mut world, level, _) = overlap_test_world();

    let removed = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 0),
        "test:solid",
    );

    assert!(world.despawn_entity(removed).is_some());

    let error = assert_rejected_relocation(
        &mut world,
        removed,
        Location::new(level, Position::new(2, 0)),
    );

    assert!(matches!(
        error,
        RelocationError::UnknownEntity(id)
            if id == removed
    ));
}


