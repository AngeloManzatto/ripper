//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::NamespaceAuthority;

use crate::ripper::actions::{
    ActionAttemptId,
    ActionAttemptIdAllocator,
};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn action_attempt_ids_are_allocated_sequentially() {
    let mut authority = NamespaceAuthority::new();

    let token = authority.allocate().unwrap();
    let namespace = token.id();

    let mut allocator =
        ActionAttemptIdAllocator::new(token);

    assert_eq!(
        allocator.allocate(),
        Some(ActionAttemptId::new(namespace, 0))
    );

    assert_eq!(
        allocator.allocate(),
        Some(ActionAttemptId::new(namespace, 1))
    );

    assert_eq!(
        allocator.allocate(),
        Some(ActionAttemptId::new(namespace, 2))
    );
}

#[test]
fn action_attempt_id_preserves_namespace_and_value() {
    let mut authority = NamespaceAuthority::new();

    let namespace = authority.allocate().unwrap().id();

    let id = ActionAttemptId::new(namespace, 42);

    assert_eq!(id.namespace(), namespace);
    assert_eq!(id.value(), 42);
}

#[test]
fn action_attempt_ids_are_namespace_isolated() {
    let mut authority = NamespaceAuthority::new();

    let mut first_allocator =
        ActionAttemptIdAllocator::new(
            authority.allocate().unwrap(),
        );

    let mut second_allocator =
        ActionAttemptIdAllocator::new(
            authority.allocate().unwrap(),
        );

    let first = first_allocator.allocate().unwrap();
    let second = second_allocator.allocate().unwrap();

    assert_eq!(first.value(), second.value());
    assert_ne!(first, second);
}