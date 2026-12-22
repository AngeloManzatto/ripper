//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::position::{Position, Offset};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::world::PlacementError;

use crate::ripper::world::spatial::movement::{
    assess_relative_movement,
    MovementAssessmentError,
};

use crate::ripper::world::spatial::placement::
    PlacementAssessmentError;

use super::fixture::{
    overlap_test_world,
    spawn_overlap_entity,
};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn relative_movement_resolves_destination() {
    let (mut world, level, _) = overlap_test_world();

    let origin = Position::new(1, 1);

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        origin,
        "test:solid",
    );

    let assessment = assess_relative_movement(
        &world,
        entity,
        Offset::new(-1, 1),
    )
    .unwrap();

    assert_eq!(
        assessment.origin,
        Location::new(level, origin)
    );

    assert_eq!(
        assessment.destination.location,
        Location::new(level, Position::new(0, 2))
    );

    assert_eq!(
        assessment.destination.solid_cells,
        vec![
            Position::new(0, 2),
            Position::new(0, 3),
        ]
    );

    assert_eq!(
        world.get_component::<Location>(entity),
        Some(&Location::new(level, origin))
    );
}

#[test]
fn relative_movement_accepts_zero_offset() {
    let (mut world, level, _) = overlap_test_world();

    let origin = Position::new(0, 0);

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        origin,
        "test:solid",
    );

    let assessment = assess_relative_movement(
        &world,
        entity,
        Offset::new(0, 0),
    )
    .unwrap();

    assert_eq!(
        assessment.origin,
        assessment.destination.location
    );

    assert!(
        assessment.destination.entity_overlaps.is_empty()
    );
}

#[test]
fn relative_movement_rejects_negative_coordinates() {
    let (mut world, level, _) = overlap_test_world();

    let origin = Position::new(0, 0);

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        origin,
        "test:solid",
    );

    let offset = Offset::new(-1, 0);

    let result = assess_relative_movement(
        &world,
        entity,
        offset,
    );

    assert!(matches!(
        result,
        Err(
            MovementAssessmentError::UnrepresentableDestination {
                origin: location,
                offset: requested,
            }
        ) if location == Location::new(level, origin)
            && requested == offset
    ));
}

#[test]
fn relative_movement_rejects_out_of_bounds_anchor() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    let result = assess_relative_movement(
        &world,
        entity,
        Offset::new(0, 4),
    );

    assert!(matches!(
        result,
        Err(
            MovementAssessmentError::InvalidDestination(
                PlacementAssessmentError::InvalidPlacement(
                    PlacementError::PositionOutOfBounds {
                        level_id,
                        position,
                    }
                )
            )
        ) if level_id == level
            && position == Position::new(0, 4)
    ));
}

#[test]
fn relative_movement_rejects_out_of_bounds_footprint() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 2),
        "test:solid",
    );

    let result = assess_relative_movement(
        &world,
        entity,
        Offset::new(0, 1),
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

#[test]
fn relative_movement_rejects_removed_entity() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    assert!(world.despawn_entity(entity).is_some());

    let result = assess_relative_movement(
        &world,
        entity,
        Offset::new(0, 1),
    );

    assert!(matches!(
        result,
        Err(MovementAssessmentError::UnknownEntity(id))
            if id == entity
    ));
}