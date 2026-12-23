//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::{
    ActionCode,
    ActionRequest,
    ActionRequestBuffer,
};

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::world::ids::EntityId;

//-----------------------------------------------------
// Test helper
//-----------------------------------------------------

fn test_actor() -> EntityId {
    let mut authority = NamespaceAuthority::new();

    let namespace = authority
        .allocate()
        .unwrap()
        .id();

    EntityId::new(namespace, 0)
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn new_action_buffer_is_empty() {
    let mut buffer = ActionRequestBuffer::new();

    assert!(buffer.is_empty());
    assert_eq!(buffer.len(), 0);
    assert!(buffer.as_slice().is_empty());
    assert!(buffer.take_all().is_empty());
}

#[test]
fn action_buffer_preserves_submission_order() {
    let mut buffer = ActionRequestBuffer::new();

    let actor_a = test_actor();
    let actor_b = test_actor();

    let first = ActionRequest::new(
        actor_a,
        ActionCode::new(255),
    );

    let second = ActionRequest::new(
        actor_b,
        ActionCode::new(0),
    );

    let third = ActionRequest::new(
        actor_a,
        ActionCode::new(7),
    );

    buffer.push(first);
    buffer.push(second);
    buffer.push(third);

    assert_eq!(buffer.len(), 3);

    assert_eq!(
        buffer.as_slice(),
        &[first, second, third]
    );
}

#[test]
fn action_buffer_preserves_duplicate_requests() {
    let mut buffer = ActionRequestBuffer::new();

    let request = ActionRequest::new(
        test_actor(),
        ActionCode::new(4),
    );

    buffer.push(request);
    buffer.push(request);
    buffer.push(request);

    assert_eq!(buffer.len(), 3);

    assert_eq!(
        buffer.as_slice(),
        &[request, request, request]
    );
}

#[test]
fn action_buffer_extracts_complete_batch() {
    let mut buffer = ActionRequestBuffer::new();

    let actor = test_actor();

    let first = ActionRequest::new(
        actor,
        ActionCode::new(1),
    );

    let second = ActionRequest::new(
        actor,
        ActionCode::new(2),
    );

    buffer.push(first);
    buffer.push(second);

    let batch = buffer.take_all();

    assert_eq!(batch, vec![first, second]);

    assert!(buffer.is_empty());
    assert_eq!(buffer.len(), 0);
}

#[test]
fn extracted_action_batches_remain_independent() {
    let mut buffer = ActionRequestBuffer::new();

    let actor = test_actor();

    let first = ActionRequest::new(
        actor,
        ActionCode::new(3),
    );

    let second = ActionRequest::new(
        actor,
        ActionCode::new(7),
    );

    buffer.push(first);

    let batch_a = buffer.take_all();

    buffer.push(second);

    let batch_b = buffer.take_all();

    assert_eq!(batch_a, vec![first]);
    assert_eq!(batch_b, vec![second]);

    assert!(buffer.is_empty());
}

