//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::{
    NamespaceAuthority,
    NamespaceToken,
    NamespaceId,
};

use std::collections::HashSet;
use crate::ripper::world::ids::{
    EntityId,
    LevelId,
    EntityIdAllocator,
};

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn namespace_token() -> NamespaceToken {
    NamespaceAuthority::new().allocate().unwrap()
}

fn namespace() -> NamespaceId {
    namespace_token().id()
}

//-----------------------------------------------------
// EntityId
//-----------------------------------------------------

#[test]
fn entity_id_preserves_its_value() {
    let namespace = namespace();
    let id = EntityId::new(namespace, 42);

    assert_eq!(id.value(), 42);
}

#[test]
fn entity_ids_with_equal_values_are_equal() {
    let namespace = namespace();
    let a = EntityId::new(namespace, 7);
    let b = EntityId::new(namespace, 7);

    assert_eq!(a, b);
}

#[test]
fn entity_ids_with_different_values_are_distinct() {
    let namespace = namespace();
    let a = EntityId::new(namespace, 7);
    let b = EntityId::new(namespace, 8);

    assert_ne!(a, b);
}

#[test]
fn entity_id_is_copyable() {
    let namespace = namespace();
    let a = EntityId::new(namespace, 42);
    let b = a;

    assert_eq!(a, b);
}

#[test]
fn entity_ids_are_hashable() {
    let namespace = namespace();
    let mut ids = HashSet::new();

    assert!(ids.insert(EntityId::new(namespace, 1)));
    assert!(ids.insert(EntityId::new(namespace, 2)));
    assert!(!ids.insert(EntityId::new(namespace, 1)));

    assert_eq!(ids.len(), 2);
}

#[test]
fn entity_ids_are_orderable() {
    let namespace = namespace();
    let mut ids = [
        EntityId::new(namespace, 3),
        EntityId::new(namespace, 1),
        EntityId::new(namespace, 2),
    ];

    ids.sort();

    assert_eq!(
        ids,
        [
            EntityId::new(namespace, 1),
            EntityId::new(namespace, 2),
            EntityId::new(namespace, 3),
        ]
    );
}

#[test]
fn entity_id_accepts_zero() {
    let namespace = namespace();
    let id = EntityId::new(namespace, 0);

    assert_eq!(id.value(), 0);
}

#[test]
fn entity_id_accepts_maximum_value() {
    let namespace = namespace();
    let id = EntityId::new(namespace, u64::MAX);

    assert_eq!(id.value(), u64::MAX);
}

//-----------------------------------------------------
// EntityIdAllocator
//-----------------------------------------------------

#[test]
fn allocator_starts_at_zero() {
    let mut allocator = EntityIdAllocator::new(namespace_token());
    let namespace = allocator.namespace();

    assert_eq!(
        allocator.allocate(),
        Some(EntityId::new(namespace, 0))
    );
}

#[test]
fn allocator_produces_sequential_ids() {
    let mut allocator = EntityIdAllocator::new(namespace_token());
    let namespace = allocator.namespace();

    assert_eq!(allocator.allocate(), Some(EntityId::new(namespace, 0)));
    assert_eq!(allocator.allocate(), Some(EntityId::new(namespace, 1)));
    assert_eq!(allocator.allocate(), Some(EntityId::new(namespace, 2)));
}

#[test]
fn allocator_produces_unique_ids() {
    let mut allocator = EntityIdAllocator::new(namespace_token());
    let mut ids = HashSet::new();

    for _ in 0..10_000 {
        assert!(ids.insert(allocator.allocate().unwrap()));
    }

    assert_eq!(ids.len(), 10_000);
}

#[test]
fn allocator_local_sequence_is_deterministic() {
    let mut authority = NamespaceAuthority::new();
    let mut a = EntityIdAllocator::new(authority.allocate().unwrap());
    let mut b = EntityIdAllocator::new(authority.allocate().unwrap());

    for expected in 0..100 {
        let id_a = a.allocate().unwrap();
        let id_b = b.allocate().unwrap();

        assert_eq!(id_a.value(), expected);
        assert_eq!(id_b.value(), expected);
        assert_ne!(id_a, id_b);
    }
}

#[test]
fn allocators_have_independent_state() {
    let mut authority = NamespaceAuthority::new();
    let mut a = EntityIdAllocator::new(authority.allocate().unwrap());
    let mut b = EntityIdAllocator::new(authority.allocate().unwrap());

    assert_ne!(a.namespace(), b.namespace());

    assert_eq!(a.allocate(), Some(EntityId::new(a.namespace(), 0)));
    assert_eq!(a.allocate(), Some(EntityId::new(a.namespace(), 1)));
    assert_eq!(b.allocate(), Some(EntityId::new(b.namespace(), 0)));
    assert_eq!(a.allocate(), Some(EntityId::new(a.namespace(), 2)));
    assert_eq!(b.allocate(), Some(EntityId::new(b.namespace(), 1)));
}

#[test]
fn allocator_preserves_issued_namespace() {
    let token = namespace_token();
    let namespace = token.id();
    let mut allocator = EntityIdAllocator::new(token);

    assert_eq!(allocator.namespace(), namespace);
    assert_eq!(allocator.allocate(), Some(EntityId::new(namespace, 0)));
}

#[test]
fn entity_id_preserves_namespace() {
    let namespace = namespace();
    let id = EntityId::new(namespace, 42);

    assert_eq!(id.namespace(), namespace);
}

//-----------------------------------------------------
// LevelId
//-----------------------------------------------------

#[test]
fn level_id_preserves_namespace_and_value() {
    let namespace = namespace();
    let id = LevelId::new(namespace, 42);

    assert_eq!(id.namespace(), namespace);
    assert_eq!(id.value(), 42);
}

#[test]
fn level_ids_with_different_values_are_distinct() {
    let namespace = namespace();

    let a = LevelId::new(namespace, 0);
    let b = LevelId::new(namespace, 1);

    assert_ne!(a, b);
}