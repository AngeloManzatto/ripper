//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;
use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::EntityId;

use super::fixture::world_with_spawn_test_level;

//-----------------------------------------------------
// Entity Location Queries
//-----------------------------------------------------

#[test]
fn world_returns_spawned_entity_location() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let location = Location::new(
        level_id,
        Position::new(1, 2),
    );

    let id = world.spawn_entity(
        EntityDefId::new(0),
        location,
    ).unwrap();

    assert_eq!(
        world.get_component::<Location>(id),
        Some(&location)
    );
}

#[test]
fn world_preserves_independent_entity_locations() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let location_a = Location::new(
        level_id,
        Position::new(0, 1),
    );

    let location_b = Location::new(
        level_id,
        Position::new(1, 2),
    );

    let a = world.spawn_entity(
        def_id,
        location_a,
    ).unwrap();

    let b = world.spawn_entity(
        def_id,
        location_b,
    ).unwrap();

    assert_eq!(
        world.get_component::<Location>(a),
        Some(&location_a)
    );

    assert_eq!(
        world.get_component::<Location>(b),
        Some(&location_b)
    );
}

#[test]
fn world_returns_none_for_unknown_entity_location() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let id = world.spawn_entity(
        EntityDefId::new(0),
        Location::new(level_id, Position::new(1, 2)),
    ).unwrap();

    let unknown_id = EntityId::new(
        id.namespace(),
        id.value() + 1,
    );

    assert!(world.get_component::<Location>(unknown_id).is_none());
}

#[test]
fn world_returns_none_for_foreign_entity_location() {
    let (mut world_a, level_a) =
        world_with_spawn_test_level();

    let (mut world_b, level_b) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let a = world_a.spawn_entity(
        def_id,
        Location::new(level_a, Position::new(0, 1)),
    ).unwrap();

    let b = world_b.spawn_entity(
        def_id,
        Location::new(level_b, Position::new(1, 2)),
    ).unwrap();

    assert_eq!(a.value(), b.value());
    assert_ne!(a, b);

    assert!(world_a.get_component::<Location>(b).is_none());
    assert!(world_b.get_component::<Location>(a).is_none());

    assert!(world_a.get_component::<Location>(a).is_some());
    assert!(world_b.get_component::<Location>(b).is_some());
}

#[test]
fn world_returns_none_for_unregistered_component_type() {
    struct UnregisteredComponent;

    let (mut world, level_id) =
        world_with_spawn_test_level();

    let id = world.spawn_entity(
        EntityDefId::new(0),
        Location::new(level_id, Position::new(1, 2)),
    ).unwrap();

    assert!(
        world.get_component::<UnregisteredComponent>(id)
            .is_none()
    );
}

//-----------------------------------------------------
// Generic Component Queries
//-----------------------------------------------------

#[test]
fn world_query_returns_no_components_in_empty_world() {
    let (world, _) =
        world_with_spawn_test_level();

    assert_eq!(
        world.query::<Location>().count(),
        0
    );
}

#[test]
fn world_query_returns_existing_entity_components() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let location_a = Location::new(
        level_id,
        Position::new(0, 1),
    );

    let location_b = Location::new(
        level_id,
        Position::new(1, 2),
    );

    let a = world.spawn_entity(
        def_id,
        location_a,
    ).unwrap();

    let b = world.spawn_entity(
        def_id,
        location_b,
    ).unwrap();

    let actual: Vec<_> = world
        .query::<Location>()
        .collect();

    assert_eq!(
        actual,
        vec![
            (a, &location_a),
            (b, &location_b),
        ]
    );
}

#[test]
fn world_query_returns_empty_for_unregistered_component() {
    struct UnregisteredComponent;

    let (mut world, level_id) =
        world_with_spawn_test_level();

    world.spawn_entity(
        EntityDefId::new(0),
        Location::new(
            level_id,
            Position::new(1, 2),
        ),
    ).unwrap();

    assert_eq!(
        world.query::<UnregisteredComponent>().count(),
        0
    );

    assert_eq!(
        world.query::<Location>().count(),
        1
    );
}
