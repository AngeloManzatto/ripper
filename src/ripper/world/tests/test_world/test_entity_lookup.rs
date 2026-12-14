//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;
use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::EntityId;

use super::fixture::world_with_spawn_test_level;

//-----------------------------------------------------
// Entity Lookup
//-----------------------------------------------------

#[test]
fn world_returns_spawned_entity() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let id = world.spawn_entity(
        def_id,
        Location::new(level_id, Position::new(1, 2)),
    ).unwrap();

    let entity = world.get_entity(id).unwrap();

    assert_eq!(entity.def_id(), def_id);
}

#[test]
fn world_entity_lookup_rejects_unknown_identity() {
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

    assert!(world.get_entity(unknown_id).is_none());
    assert!(world.get_entity(id).is_some());
}

#[test]
fn world_entity_lookup_rejects_foreign_identity() {
    let (mut world_a, level_a) =
        world_with_spawn_test_level();

    let (mut world_b, level_b) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let a = world_a.spawn_entity(
        def_id,
        Location::new(level_a, Position::new(1, 2)),
    ).unwrap();

    let b = world_b.spawn_entity(
        def_id,
        Location::new(level_b, Position::new(1, 2)),
    ).unwrap();

    assert_eq!(a.value(), b.value());
    assert_ne!(a, b);

    assert!(world_a.get_entity(b).is_none());
    assert!(world_b.get_entity(a).is_none());

    assert!(world_a.get_entity(a).is_some());
    assert!(world_b.get_entity(b).is_some());
}

#[test]
fn world_entity_lookup_rejects_retired_identity() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let location = Location::new(
        level_id,
        Position::new(1, 2),
    );

    let old_id = world.spawn_entity(
        def_id,
        location,
    ).unwrap();

    assert!(world.despawn_entity(old_id).is_some());

    let new_id = world.spawn_entity(
        def_id,
        location,
    ).unwrap();

    assert_ne!(old_id, new_id);

    assert!(world.get_entity(old_id).is_none());

    assert_eq!(
        world.get_entity(new_id).unwrap().def_id(),
        def_id
    );
}