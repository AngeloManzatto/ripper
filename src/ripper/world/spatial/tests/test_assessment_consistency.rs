//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::position::{Position, Offset};

use crate::ripper::world::components::location::Location;

use crate::ripper::world::spatial::collision::
    entity_overlaps;

use crate::ripper::world::spatial::index::
    build_solid_index;

use crate::ripper::world::spatial::movement::{
    assess_movement,
    assess_relative_movement,
};

use super::fixture::{
    overlap_test_world,
    spawn_overlap_entity,
};

//-----------------------------------------------------
// Assessment equivalence
//-----------------------------------------------------

#[test]
fn absolute_and_relative_assessments_are_equivalent() {
    let (mut world, level, _) = overlap_test_world();

    let origin = Position::new(1, 1);

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        origin,
        "test:solid",
    );

    spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 2),
        "test:solid",
    );

    for row in 0..3 {
        for col in 0..3 {
            let position = Position::new(row, col);

            let offset = Offset::new(
                row as isize - origin.row as isize,
                col as isize - origin.col as isize,
            );

            let absolute = assess_movement(
                &world,
                entity,
                Location::new(level, position),
            )
            .unwrap();

            let relative = assess_relative_movement(
                &world,
                entity,
                offset,
            )
            .unwrap();

            assert_eq!(
                absolute,
                relative,
                "assessment mismatch at ({row}, {col})"
            );
        }
    }
}

//-----------------------------------------------------
// Reference consistency
//-----------------------------------------------------

#[test]
fn movement_assessment_matches_reference_overlaps() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let mover = spawn_overlap_entity(
        &mut world,
        level_a,
        Position::new(1, 1),
        "test:solid",
    );

    spawn_overlap_entity(
        &mut world,
        level_a,
        Position::new(0, 0),
        "test:solid",
    );

    spawn_overlap_entity(
        &mut world,
        level_a,
        Position::new(1, 2),
        "test:solid",
    );

    spawn_overlap_entity(
        &mut world,
        level_b,
        Position::new(2, 1),
        "test:solid",
    );

    spawn_overlap_entity(
        &mut world,
        level_b,
        Position::new(0, 0),
        "test:plate",
    );

    for level in [level_a, level_b] {
        for row in 0..3 {
            for col in 0..3 {
                let destination = Location::new(
                    level,
                    Position::new(row, col),
                );

                let assessment = assess_movement(
                    &world,
                    mover,
                    destination,
                )
                .unwrap();

                let reference = entity_overlaps(
                    &world,
                    level,
                    &assessment.destination.solid_cells,
                    Some(mover),
                )
                .unwrap();

                assert_eq!(
                    assessment.destination.entity_overlaps,
                    reference,
                );
            }
        }
    }
}

//-----------------------------------------------------
// Assessment purity
//-----------------------------------------------------

#[test]
fn assessments_preserve_world_state() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 1),
        "test:solid",
    );

    spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    let before_index = build_solid_index(&world).unwrap();

    let before_locations: Vec<_> = world
        .query::<Location>()
        .map(|(id, location)| (id, *location))
        .collect();

    let before_count = world.entity_count();

    // A valid assessment intersecting another entity.
    assert!(
        assess_relative_movement(
            &world,
            entity,
            Offset::new(-1, -1),
        )
        .is_ok()
    );

    // An unrepresentable destination.
    assert!(
        assess_relative_movement(
            &world,
            entity,
            Offset::new(-2, 0),
        )
        .is_err()
    );

    // A geometrically invalid solid footprint.
    assert!(
        assess_movement(
            &world,
            entity,
            Location::new(level, Position::new(0, 3)),
        )
        .is_err()
    );

    let after_locations: Vec<_> = world
        .query::<Location>()
        .map(|(id, location)| (id, *location))
        .collect();

    assert_eq!(world.entity_count(), before_count);
    assert_eq!(before_locations, after_locations);
    assert_eq!(world.solid_index(), &before_index);
    assert_eq!(
        build_solid_index(&world).unwrap(),
        before_index
    );
}

//-----------------------------------------------------
// Lifecycle consistency
//-----------------------------------------------------

#[test]
fn movement_assessment_reflects_world_lifecycle() {
    let (mut world, level, _) = overlap_test_world();

    let mover = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    let destination = Location::new(
        level,
        Position::new(0, 1),
    );

    let before = assess_movement(
        &world,
        mover,
        destination,
    )
    .unwrap();

    assert!(
        before.destination.entity_overlaps.is_empty()
    );

    let obstacle = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 2),
        "test:solid",
    );

    let during = assess_movement(
        &world,
        mover,
        destination,
    )
    .unwrap();

    assert_eq!(
        during.destination.entity_overlaps.len(),
        1
    );

    assert_eq!(
        during.destination.entity_overlaps[0].entity_id,
        obstacle
    );

    assert!(world.despawn_entity(obstacle).is_some());

    let after = assess_movement(
        &world,
        mover,
        destination,
    )
    .unwrap();

    assert_eq!(before, after);

    assert_eq!(
        world.solid_index(),
        &build_solid_index(&world).unwrap()
    );
}

