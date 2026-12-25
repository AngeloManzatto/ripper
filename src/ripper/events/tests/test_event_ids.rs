//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::NamespaceAuthority;

use crate::ripper::events::{
    EventId,
    EventIdAllocator,
};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn event_allocator_produces_sequential_ids() {
    let mut authority = NamespaceAuthority::new();

    let token = authority.allocate().unwrap();
    let namespace = token.id();

    let mut allocator = EventIdAllocator::new(token);

    assert_eq!(
        allocator.allocate(),
        Some(EventId::new(namespace, 0))
    );

    assert_eq!(
        allocator.allocate(),
        Some(EventId::new(namespace, 1))
    );

    assert_eq!(
        allocator.allocate(),
        Some(EventId::new(namespace, 2))
    );
}

#[test]
fn event_id_preserves_namespace_and_value() {
    let mut authority = NamespaceAuthority::new();

    let namespace = authority.allocate().unwrap().id();

    let id = EventId::new(namespace, 42);

    assert_eq!(id.namespace(), namespace);
    assert_eq!(id.value(), 42);
}

#[test]
fn event_ids_from_different_namespaces_are_distinct() {
    let mut authority = NamespaceAuthority::new();

    let mut first_allocator = EventIdAllocator::new(
        authority.allocate().unwrap(),
    );

    let mut second_allocator = EventIdAllocator::new(
        authority.allocate().unwrap(),
    );

    let first = first_allocator.allocate().unwrap();
    let second = second_allocator.allocate().unwrap();

    assert_eq!(first.value(), second.value());

    assert_ne!(first.namespace(), second.namespace());
    assert_ne!(first, second);
}

#[test]
fn event_ids_from_different_authorities_are_distinct() {
    let mut first_authority = NamespaceAuthority::new();
    let mut second_authority = NamespaceAuthority::new();

    let mut first_allocator = EventIdAllocator::new(
        first_authority.allocate().unwrap(),
    );

    let mut second_allocator = EventIdAllocator::new(
        second_authority.allocate().unwrap(),
    );

    let first = first_allocator.allocate().unwrap();
    let second = second_allocator.allocate().unwrap();

    assert_eq!(first.value(), second.value());
    assert_ne!(first, second);
}