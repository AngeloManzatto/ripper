//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;
use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::LevelId;
use crate::ripper::world::world::PlacementError;
use crate::ripper::world::world::SpawnError;

use super::fixture::world_with_spawn_test_level;

//-----------------------------------------------------
// Entity Spawning
//-----------------------------------------------------

#[test]
fn world_can_spawn_an_entity() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let location = Location::new(
        level_id,
        Position::new(1, 2),
    );

    assert_eq!(world.entity_count(), 0);
    assert_eq!(world.location_count(), 0);

    let id = world
        .spawn_entity(def_id, location)
        .unwrap();

    assert_eq!(id.value(), 0);

    assert_eq!(world.entity_count(), 1);
    assert_eq!(world.location_count(), 1);
}

#[test]
fn world_spawns_independent_entities_sharing_definition() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let a = world.spawn_entity(
        def_id,
        Location::new(level_id, Position::new(0, 1)),
    ).unwrap();

    let b = world.spawn_entity(
        def_id,
        Location::new(level_id, Position::new(1, 2)),
    ).unwrap();

    assert_ne!(a, b);

    assert_eq!(world.entity_count(), 2);
    assert_eq!(world.location_count(), 2);
}

#[test]
fn world_rejects_spawn_with_unknown_definition() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(1);

    let location = Location::new(
        level_id,
        Position::new(1, 2),
    );

    let result = world.spawn_entity(def_id, location);

    assert_eq!(
        result,
        Err(SpawnError::InvalidPlacement(
            PlacementError::UnknownEntityDefinition(def_id)
        ))
    );

    assert_eq!(world.entity_count(), 0);
    assert_eq!(world.location_count(), 0);
}

#[test]
fn world_rejects_spawn_with_unknown_level() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let unknown_level_id = LevelId::new(
        level_id.namespace(),
        level_id.value() + 1,
    );

    let location = Location::new(
        unknown_level_id,
        Position::new(1, 2),
    );

    let result = world.spawn_entity(
        EntityDefId::new(0),
        location,
    );

    assert_eq!(
        result,
        Err(SpawnError::InvalidPlacement(
            PlacementError::UnknownLevel(unknown_level_id)
        ))
    );

    assert_eq!(world.entity_count(), 0);
    assert_eq!(world.location_count(), 0);
}

#[test]
fn world_rejects_spawn_in_foreign_level() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let (_foreign_world, foreign_level_id) =
        world_with_spawn_test_level();

    assert_eq!(level_id.value(), foreign_level_id.value());
    assert_ne!(level_id, foreign_level_id);

    let location = Location::new(
        foreign_level_id,
        Position::new(1, 2),
    );

    let result = world.spawn_entity(
        EntityDefId::new(0),
        location,
    );

    assert_eq!(
        result,
        Err(SpawnError::InvalidPlacement(
            PlacementError::UnknownLevel(foreign_level_id)
        ))
    );

    assert_eq!(world.entity_count(), 0);
    assert_eq!(world.location_count(), 0);
}

#[test]
fn world_rejects_spawn_outside_level_boundaries() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let positions = [
        Position::new(2, 0),
        Position::new(0, 3),
    ];

    for position in positions {
        let location = Location::new(level_id, position);

        let result = world.spawn_entity(
            EntityDefId::new(0),
            location,
        );

        assert_eq!(
            result,
            Err(SpawnError::InvalidPlacement(
                PlacementError::PositionOutOfBounds {
                    level_id,
                    position,
                }
            ))
        );

        assert_eq!(world.entity_count(), 0);
        assert_eq!(world.location_count(), 0);
    }
}

#[test]
fn failed_spawn_preserves_world_state_and_identity_allocation() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let first = world.spawn_entity(
        def_id,
        Location::new(level_id, Position::new(0, 1)),
    ).unwrap();

    assert_eq!(first.value(), 0);

    let invalid_location = Location::new(
        level_id,
        Position::new(10, 10),
    );

    assert!(
        world.spawn_entity(
            def_id,
            invalid_location,
        ).is_err()
    );

    assert_eq!(world.entity_count(), 1);
    assert_eq!(world.location_count(), 1);

    let second = world.spawn_entity(
        def_id,
        Location::new(level_id, Position::new(1, 2)),
    ).unwrap();

    assert_eq!(second.value(), first.value() + 1);

    assert_eq!(world.entity_count(), 2);
    assert_eq!(world.location_count(), 2);
}
