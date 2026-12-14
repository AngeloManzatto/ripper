//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;
use crate::ripper::world::components::location::Location;
use crate::ripper::world::world::LevelRemoveError;
use crate::ripper::world::world::World;

use super::fixture::world_with_two_spawn_test_levels;

//-----------------------------------------------------
// World Integration Helpers
//-----------------------------------------------------

fn assert_placement_invariants(world: &World) {
    let locations: Vec<_> = world
        .query::<Location>()
        .collect();

    assert_eq!(locations.len(), world.entity_count());
    assert_eq!(locations.len(), world.location_count());

    for (id, location) in locations {
        assert!(world.get_level(location.level_id()).is_some());

        assert!(world.validate_location(*location).is_ok());

        assert_eq!(
            world.get_component::<Location>(id),
            Some(location)
        );
    }
}

//-----------------------------------------------------
// World Integration
//-----------------------------------------------------

#[test]
fn world_preserves_invariants_throughout_runtime_lifecycle() {
    let (mut world, level_a, level_b) =
        world_with_two_spawn_test_levels();

    assert_placement_invariants(&world);

    let def_id = EntityDefId::new(0);

    let location_a = Location::new(
        level_a,
        Position::new(1, 2),
    );

    let location_b = Location::new(
        level_b,
        Position::new(1, 2),
    );

    // Populate independent levels.

    let a = world.spawn_entity(
        def_id,
        location_a,
    ).unwrap();

    let b = world.spawn_entity(
        def_id,
        location_b,
    ).unwrap();

    assert_placement_invariants(&world);

    // Reject an invalid placement.

    let invalid_location = Location::new(
        level_a,
        Position::new(100, 100),
    );

    assert!(
        world.spawn_entity(
            def_id,
            invalid_location,
        ).is_err()
    );

    assert_placement_invariants(&world);

    // Reject removal of an occupied level.

    assert_eq!(
        world.remove_level(level_a).unwrap_err(),
        LevelRemoveError::OccupiedLevel(level_a)
    );

    assert_placement_invariants(&world);

    // Remove an entity and its now-unoccupied level.

    assert!(world.despawn_entity(a).is_some());

    assert_placement_invariants(&world);

    let removed_level = world
        .remove_level(level_a)
        .unwrap();

    assert_placement_invariants(&world);

    // Reinsert the same level with a new identity.

    let new_level_id = world
        .add_level(removed_level)
        .unwrap();

    assert_ne!(level_a, new_level_id);

    let new_location = Location::new(
        new_level_id,
        Position::new(1, 2),
    );

    let c = world.spawn_entity(
        def_id,
        new_location,
    ).unwrap();

    assert_ne!(a, c);

    assert_placement_invariants(&world);

    // Verify the surviving independent entity.

    assert_eq!(
        world.get_component::<Location>(b),
        Some(&location_b)
    );

    // Clean up the entire world.

    assert!(world.despawn_entity(b).is_some());
    assert!(world.despawn_entity(c).is_some());

    assert!(world.remove_level(level_b).is_ok());
    assert!(world.remove_level(new_level_id).is_ok());

    assert_placement_invariants(&world);

    assert_eq!(world.level_count(), 0);
    assert_eq!(world.entity_count(), 0);
    assert_eq!(world.location_count(), 0);
}
