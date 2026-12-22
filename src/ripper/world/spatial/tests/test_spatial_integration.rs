//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::position::{Position, Offset};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::world::World;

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
// Consistency helper
//-----------------------------------------------------

/// Verifies that the spatial index agrees with
/// the authoritative world state.
fn assert_spatial_consistency(world: &World) {
    assert_eq!(
        world.location_count(),
        world.entity_count()
    );

    assert_eq!(
        world.solid_index().entity_count(),
        world.entity_count()
    );

    assert_eq!(
        world.solid_index(),
        &build_solid_index(world).unwrap()
    );
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn complete_spatial_lifecycle_preserves_consistency() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    assert_spatial_consistency(&world);

    let entity = spawn_overlap_entity(
        &mut world,
        level_a,
        Position::new(0, 0),
        "test:solid",
    );

    assert_spatial_consistency(&world);

    let obstacle = spawn_overlap_entity(
        &mut world,
        level_b,
        Position::new(0, 2),
        "test:solid",
    );

    assert_spatial_consistency(&world);

    // Assess relative movement.
    let assessment = assess_relative_movement(
        &world,
        entity,
        Offset::new(0, 1),
    )
    .unwrap();

    assert!(
        assessment.destination.entity_overlaps.is_empty()
    );

    assert_spatial_consistency(&world);

    // Commit the relocation.
    world.relocate_entity(
        entity,
        assessment.destination.location,
    )
    .unwrap();

    assert_spatial_consistency(&world);

    // Assess a cross-level destination.
    let destination = Location::new(
        level_b,
        Position::new(0, 1),
    );

    let assessment = assess_movement(
        &world,
        entity,
        destination,
    )
    .unwrap();

    assert_eq!(
        assessment.destination.entity_overlaps.len(),
        1
    );

    assert_eq!(
        assessment.destination.entity_overlaps[0].entity_id,
        obstacle
    );

    // The test permits the overlap when committing the
    // relocation, independently of future gameplay rules.
    world.relocate_entity(entity, destination).unwrap();

    assert_spatial_consistency(&world);

    // Remove the obstacle.
    assert!(world.despawn_entity(obstacle).is_some());

    assert_spatial_consistency(&world);

    // Reassess the entity's current position.
    let assessment = assess_relative_movement(
        &world,
        entity,
        Offset::new(0, 0),
    )
    .unwrap();

    assert!(
        assessment.destination.entity_overlaps.is_empty()
    );

    // Remove the remaining entity.
    assert!(world.despawn_entity(entity).is_some());

    assert_spatial_consistency(&world);

    // Both levels are now unoccupied.
    assert!(world.remove_level(level_a).is_ok());
    assert!(world.remove_level(level_b).is_ok());

    assert_eq!(world.level_count(), 0);
    assert_eq!(world.entity_count(), 0);
    assert_eq!(world.solid_index().occupied_cell_count(), 0);

    assert_spatial_consistency(&world);
}

#[test]
fn relocation_to_current_location_is_idempotent() {
    let (mut world, level, _) = overlap_test_world();

    let location = Location::new(
        level,
        Position::new(0, 0),
    );

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        location.position(),
        "test:solid",
    );

    spawn_overlap_entity(
        &mut world,
        level,
        location.position(),
        "test:solid",
    );

    let before = build_solid_index(&world).unwrap();

    for _ in 0..3 {
        let previous = world
            .relocate_entity(entity, location)
            .unwrap();

        assert_eq!(previous, location);

        assert_eq!(
            world.get_component::<Location>(entity),
            Some(&location)
        );

        assert_eq!(world.solid_index(), &before);

        assert_spatial_consistency(&world);
    }
}

