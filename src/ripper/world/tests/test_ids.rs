//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashSet;
use crate::ripper::world::ids::{
    EntityId,
    EntityIdAllocator,
};

//-----------------------------------------------------
// EntityId
//-----------------------------------------------------

#[test]
fn entity_id_preserves_its_value() {
    let id = EntityId::new(42);

    assert_eq!(id.value(), 42);
}

#[test]
fn entity_ids_with_equal_values_are_equal() {
    let a = EntityId::new(7);
    let b = EntityId::new(7);

    assert_eq!(a, b);
}

#[test]
fn entity_ids_with_different_values_are_distinct() {
    let a = EntityId::new(7);
    let b = EntityId::new(8);

    assert_ne!(a, b);
}

#[test]
fn entity_id_is_copyable() {
    let a = EntityId::new(42);
    let b = a;

    assert_eq!(a, b);
}

#[test]
fn entity_ids_are_hashable() {
    let mut ids = HashSet::new();

    assert!(ids.insert(EntityId::new(1)));
    assert!(ids.insert(EntityId::new(2)));
    assert!(!ids.insert(EntityId::new(1)));

    assert_eq!(ids.len(), 2);
}

#[test]
fn entity_ids_are_orderable() {
    let mut ids = [
        EntityId::new(3),
        EntityId::new(1),
        EntityId::new(2),
    ];

    ids.sort();

    assert_eq!(
        ids,
        [
            EntityId::new(1),
            EntityId::new(2),
            EntityId::new(3),
        ]
    );
}

#[test]
fn entity_id_accepts_zero() {
    let id = EntityId::new(0);

    assert_eq!(id.value(), 0);
}

#[test]
fn entity_id_accepts_maximum_value() {
    let id = EntityId::new(u64::MAX);

    assert_eq!(id.value(), u64::MAX);
}

//-----------------------------------------------------
// EntityIdAllocator
//-----------------------------------------------------

#[test]
fn allocator_starts_at_zero() {
    let mut allocator = EntityIdAllocator::new();

    assert_eq!(
        allocator.allocate(),
        Some(EntityId::new(0))
    );
}

#[test]
fn allocator_produces_sequential_ids() {
    let mut allocator = EntityIdAllocator::new();

    assert_eq!(allocator.allocate(), Some(EntityId::new(0)));
    assert_eq!(allocator.allocate(), Some(EntityId::new(1)));
    assert_eq!(allocator.allocate(), Some(EntityId::new(2)));
}

#[test]
fn allocator_produces_unique_ids() {
    let mut allocator = EntityIdAllocator::new();
    let mut ids = HashSet::new();

    for _ in 0..10_000 {
        assert!(ids.insert(allocator.allocate().unwrap()));
    }

    assert_eq!(ids.len(), 10_000);
}

#[test]
fn allocator_is_deterministic() {
    let mut a = EntityIdAllocator::new();
    let mut b = EntityIdAllocator::new();

    for _ in 0..100 {
        assert_eq!(a.allocate(), b.allocate());
    }
}

#[test]
fn allocators_have_independent_state() {
    let mut a = EntityIdAllocator::new();
    let mut b = EntityIdAllocator::new();

    assert_eq!(a.allocate(), Some(EntityId::new(0)));
    assert_eq!(a.allocate(), Some(EntityId::new(1)));

    assert_eq!(b.allocate(), Some(EntityId::new(0)));

    assert_eq!(a.allocate(), Some(EntityId::new(2)));
    assert_eq!(b.allocate(), Some(EntityId::new(1)));
}

#[test]
fn default_allocator_starts_at_zero() {
    let mut allocator = EntityIdAllocator::default();

    assert_eq!(
        allocator.allocate(),
        Some(EntityId::new(0))
    );
}
