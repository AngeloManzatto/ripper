//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;
use crate::ripper::test_support::base_registry;
use crate::ripper::world::world::World;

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
