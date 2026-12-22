//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::position::Position;
use crate::ripper::world::components::location::Location;
use crate::ripper::world::world::PlacementError;

use crate::ripper::world::spatial::collision::EntityOverlap;

use crate::ripper::world::spatial::placement::
    PlacementAssessmentError;

use crate::ripper::world::spatial::movement::{
    assess_movement,
    MovementAssessmentError,
};

use super::fixture::{
    overlap_test_world,
    spawn_overlap_entity,
};

#[test]
fn movement_assessment_ignores_self_overlap() {
    let (mut world, level, _) = overlap_test_world();

    let origin = Location::new(
        level,
        Position::new(0, 0),
    );

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        origin.position(),
        "test:solid",
    );

    let destination = Location::new(
        level,
        Position::new(0, 1),
    );

    let assessment = assess_movement(
        &world,
        entity,
        destination,
    )
    .unwrap();

    assert_eq!(assessment.entity_id, entity);
    assert_eq!(assessment.origin, origin);
    assert_eq!(assessment.destination.location, destination);

    assert_eq!(
        assessment.destination.solid_cells,
        vec![
            Position::new(0, 1),
            Position::new(0, 2),
        ]
    );

    assert!(
        assessment.destination.entity_overlaps.is_empty()
    );

    // Assessment must not move the entity.
    assert_eq!(
        world.get_component::<Location>(entity),
        Some(&origin)
    );

    // The spatial index must remain unchanged.
    assert!(
        world.solid_index()
            .entities_at(level, Position::new(0, 2))
            .next()
            .is_none()
    );
}

#[test]
fn movement_assessment_reports_other_entities() {
    let (mut world, level, _) = overlap_test_world();

    let mover = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    let obstacle = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 2),
        "test:solid",
    );

    let destination = Location::new(
        level,
        Position::new(0, 1),
    );

    let assessment = assess_movement(
        &world,
        mover,
        destination,
    )
    .unwrap();

    assert_eq!(
        assessment.destination.entity_overlaps,
        vec![EntityOverlap {
            entity_id: obstacle,
            position: Position::new(0, 2),
        }]
    );
}

#[test]
fn movement_assessment_supports_cross_level_destinations() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let position = Position::new(0, 0);

    let mover = spawn_overlap_entity(
        &mut world,
        level_a,
        position,
        "test:solid",
    );

    let obstacle = spawn_overlap_entity(
        &mut world,
        level_b,
        position,
        "test:solid",
    );

    let destination = Location::new(level_b, position);

    let assessment = assess_movement(
        &world,
        mover,
        destination,
    )
    .unwrap();

    assert_eq!(
        assessment.origin.level_id(),
        level_a
    );

    assert_eq!(
        assessment.destination.location.level_id(),
        level_b
    );

    assert_eq!(
        assessment.destination.entity_overlaps,
        vec![EntityOverlap {
            entity_id: obstacle,
            position,
        }]
    );
}

#[test]
fn movement_assessment_rejects_foreign_entity() {
    let (world, level, _) = overlap_test_world();

    let (mut foreign_world, foreign_level, _) =
        overlap_test_world();

    let foreign_entity = spawn_overlap_entity(
        &mut foreign_world,
        foreign_level,
        Position::new(0, 0),
        "test:solid",
    );

    let destination = Location::new(
        level,
        Position::new(0, 1),
    );

    let result = assess_movement(
        &world,
        foreign_entity,
        destination,
    );

    assert!(matches!(
        result,
        Err(MovementAssessmentError::UnknownEntity(id))
            if id == foreign_entity
    ));
}

#[test]
fn movement_assessment_rejects_removed_entity() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    assert!(world.despawn_entity(entity).is_some());

    let destination = Location::new(
        level,
        Position::new(0, 1),
    );

    let result = assess_movement(
        &world,
        entity,
        destination,
    );

    assert!(matches!(
        result,
        Err(MovementAssessmentError::UnknownEntity(id))
            if id == entity
    ));
}

#[test]
fn movement_assessment_rejects_invalid_destination() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    let destination = Location::new(
        level,
        Position::new(0, 3),
    );

    let result = assess_movement(
        &world,
        entity,
        destination,
    );

    assert!(matches!(
        result,
        Err(
            MovementAssessmentError::InvalidDestination(
                PlacementAssessmentError::InvalidPlacement(
                    PlacementError::FootprintOutOfBounds {
                        level_id,
                        position,
                    }
                )
            )
        ) if level_id == level
            && position == Position::new(0, 4)
    ));
}