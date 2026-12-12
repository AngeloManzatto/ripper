//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::test_support::base_registry;
use crate::ripper::world::world::World;

use crate::ripper::world::ids::LevelId;
use crate::ripper::world::level::Level;
use crate::ripper::world::world::LevelInsertError;

//-----------------------------------------------------
// World construction
//-----------------------------------------------------

#[test]
fn new_world_starts_empty() {
    let registry = Arc::new(base_registry());

    let world = World::new(registry);

    assert_eq!(world.level_count(), 0);
    assert_eq!(world.entity_count(), 0);
    assert_eq!(world.location_count(), 0);
}

#[test]
fn world_preserves_shared_registry() {
    let registry = Arc::new(base_registry());

    let world = World::new(Arc::clone(&registry));

    assert!(std::ptr::eq(
        world.registry(),
        registry.as_ref(),
    ));
}

#[test]
fn independent_worlds_have_distinct_authorities() {
    let registry = Arc::new(base_registry());

    let a = World::new(Arc::clone(&registry));
    let b = World::new(Arc::clone(&registry));

    assert_ne!(a.authority_id(), b.authority_id());
}

//-----------------------------------------------------
// Level insertion and lookup
//-----------------------------------------------------

#[test]
fn level_can_be_added_to_world() {
    let registry = Arc::new(base_registry());

    let mut world = World::new(Arc::clone(&registry));

    let level = Level::from_layout(
        "#.",
        registry,
    ).unwrap();

    let id: LevelId = world.add_level(level).unwrap();

    assert_eq!(id.value(), 0);
    assert_eq!(
        id.namespace().authority(),
        world.authority_id(),
    );

    assert_eq!(world.level_count(), 1);

    let stored_level = world.get_level(id).unwrap();

    assert_eq!(stored_level.terrain().width(), 2);
}

#[test]
fn world_can_contain_multiple_levels() {
    let registry = Arc::new(base_registry());

    let mut world = World::new(Arc::clone(&registry));

    let first = Level::from_layout(
        "#.",
        Arc::clone(&registry),
    ).unwrap();

    let second = Level::from_layout(
        "...",
        Arc::clone(&registry),
    ).unwrap();

    let a = world.add_level(first).unwrap();
    let b = world.add_level(second).unwrap();

    assert_ne!(a, b);
    assert_eq!(a.namespace(), b.namespace());

    assert_eq!(world.level_count(), 2);

    assert_eq!(
        world.get_level(a).unwrap().terrain().width(),
        2,
    );

    assert_eq!(
        world.get_level(b).unwrap().terrain().width(),
        3,
    );
}

#[test]
fn world_rejects_level_with_different_registry() {
    let registry = Arc::new(base_registry());
    let other_registry = Arc::new(base_registry());

    let mut world = World::new(Arc::clone(&registry));

    let level = Level::from_layout(
        "#.",
        Arc::clone(&other_registry),
    ).unwrap();

    match world.add_level(level) {
        Err(LevelInsertError::RegistryMismatch(returned)) => {
            assert!(std::ptr::eq(
                returned.registry(),
                other_registry.as_ref(),
            ));
        }

        _ => panic!("expected registry mismatch"),
    }

    assert_eq!(world.level_count(), 0);

    let valid_level = Level::from_layout(
        "#.",
        registry,
    ).unwrap();

    let id = world.add_level(valid_level).unwrap();

    assert_eq!(id.value(), 0);
}

#[test]
fn unknown_level_identity_returns_none() {
    let registry = Arc::new(base_registry());

    let mut world = World::new(Arc::clone(&registry));

    let level = Level::from_layout(
        "#.",
        registry,
    ).unwrap();

    let id = world.add_level(level).unwrap();

    let unknown = LevelId::new(id.namespace(), 42);

    assert!(world.get_level(unknown).is_none());
}

#[test]
fn foreign_level_identity_cannot_access_local_level() {
    let registry = Arc::new(base_registry());

    let mut a = World::new(Arc::clone(&registry));
    let mut b = World::new(Arc::clone(&registry));

    let first = Level::from_layout(
        "#.",
        Arc::clone(&registry),
    ).unwrap();

    let second = Level::from_layout(
        "...",
        registry,
    ).unwrap();

    let id_a = a.add_level(first).unwrap();
    let id_b = b.add_level(second).unwrap();

    assert_eq!(id_a.value(), id_b.value());
    assert_ne!(id_a, id_b);

    assert!(a.get_level(id_b).is_none());
    assert!(b.get_level(id_a).is_none());

    assert!(a.get_level(id_a).is_some());
    assert!(b.get_level(id_b).is_some());
}