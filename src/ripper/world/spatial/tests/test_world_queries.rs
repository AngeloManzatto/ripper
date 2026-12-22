//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::position::Position;

use crate::ripper::world::spatial::collision::{
    entity_overlaps,
    EntityOverlap,
    EntityOverlapError,
};

use super::fixture::{
    overlap_test_world,
    spawn_overlap_entity,
};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn world_solid_overlaps_matches_reference_scan() {
    let (mut world, level, _) = overlap_test_world();

    spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 1),
        "test:solid",
    );

    let candidate = [
        Position::new(0, 1),
        Position::new(0, 2),
    ];

    let indexed = world
        .solid_overlaps(level, &candidate, None)
        .unwrap();

    let reference = entity_overlaps(
        &world,
        level,
        &candidate,
        None,
    )
    .unwrap();

    assert_eq!(indexed, reference);
    assert_eq!(indexed.len(), 2);
}

#[test]
fn world_solid_overlaps_excludes_requested_entity() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    let candidate = [Position::new(0, 1)];

    let overlaps = world
        .solid_overlaps(level, &candidate, Some(entity))
        .unwrap();

    assert!(overlaps.is_empty());
}

#[test]
fn world_solid_overlaps_isolates_levels() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let entity_a = spawn_overlap_entity(
        &mut world,
        level_a,
        Position::new(0, 0),
        "test:solid",
    );

    spawn_overlap_entity(
        &mut world,
        level_b,
        Position::new(0, 0),
        "test:solid",
    );

    let position = Position::new(0, 0);

    let overlaps = world
        .solid_overlaps(level_a, &[position], None)
        .unwrap();

    assert_eq!(
        overlaps,
        vec![EntityOverlap {
            entity_id: entity_a,
            position,
        }]
    );
}

#[test]
fn world_solid_overlaps_rejects_foreign_level() {
    let (world, _, _) = overlap_test_world();
    let (_foreign_world, foreign_level, _) =
        overlap_test_world();

    let result = world.solid_overlaps(
        foreign_level,
        &[],
        None,
    );

    assert!(matches!(
        result,
        Err(EntityOverlapError::UnknownLevel(id))
            if id == foreign_level
    ));
}

#[test]
fn world_solid_overlaps_rejects_removed_level() {
    let (mut world, level, _) = overlap_test_world();

    assert!(world.remove_level(level).is_ok());

    let result = world.solid_overlaps(level, &[], None);

    assert!(matches!(
        result,
        Err(EntityOverlapError::UnknownLevel(id))
            if id == level
    ));
}

#[test]
fn world_solid_overlaps_reflects_entity_lifecycle() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(0, 0);
    let candidate = [position];

    assert!(
        world
            .solid_overlaps(level, &candidate, None)
            .unwrap()
            .is_empty()
    );

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        position,
        "test:solid",
    );

    assert_eq!(
        world
            .solid_overlaps(level, &candidate, None)
            .unwrap(),
        vec![EntityOverlap {
            entity_id: entity,
            position,
        }]
    );

    assert!(world.despawn_entity(entity).is_some());

    assert!(
        world
            .solid_overlaps(level, &candidate, None)
            .unwrap()
            .is_empty()
    );
}