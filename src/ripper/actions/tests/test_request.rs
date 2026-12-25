//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::payload::{Payload, RuntimeValue};

use crate::ripper::actions::{ActionCode, ActionRequest};

use crate::ripper::world::ids::EntityId;

//-----------------------------------------------------
// Test helper
//-----------------------------------------------------

fn test_actor() -> EntityId {
    let mut authority = NamespaceAuthority::new();

    let namespace = authority.allocate().unwrap().id();

    EntityId::new(namespace, 0)
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn action_request_preserves_actor_and_code() {
    let actor = test_actor();
    let code = ActionCode::new(42);

    let request = ActionRequest::new(actor, code);

    assert_eq!(request.actor(), actor);
    assert_eq!(request.code(), code);

    assert_eq!(request, ActionRequest::new(actor, code));
}

#[test]
fn requests_from_different_actors_are_distinct() {
    let actor_a = test_actor();

    let actor_b = EntityId::new(actor_a.namespace(), 1);

    let code = ActionCode::new(7);

    let first = ActionRequest::new(actor_a, code);
    let second = ActionRequest::new(actor_b, code);

    assert_ne!(first, second);
}

#[test]
fn requests_with_different_codes_are_distinct() {
    let actor = test_actor();

    let first = ActionRequest::new(actor, ActionCode::new(1));

    let second = ActionRequest::new(actor, ActionCode::new(2));

    assert_ne!(first, second);
}

#[test]
fn requests_preserve_namespaced_actor_identity() {
    let actor_a = test_actor();
    let actor_b = test_actor();

    // Both have the same local numerical identity,
    // but belong to independent authorities.
    assert_eq!(actor_a.value(), actor_b.value());
    assert_ne!(actor_a, actor_b);

    let code = ActionCode::new(0);

    let first = ActionRequest::new(actor_a, code);
    let second = ActionRequest::new(actor_b, code);

    assert_ne!(first, second);
}

#[test]
fn action_request_preserves_runtime_parameters() {
    let mut authority = NamespaceAuthority::new();
    let namespace = authority.allocate().unwrap().id();

    let actor = EntityId::new(namespace, 0);

    let parameters = Payload::new([
        ("amount", RuntimeValue::Integer(42)),
    ]).unwrap();

    let request = ActionRequest::with_parameters(
        actor,
        ActionCode::new(5),
        parameters,
    );

    assert_eq!(request.actor(), actor);
    assert_eq!(request.code(), ActionCode::new(5));

    assert_eq!(
        request.parameters().get("amount"),
        Some(&RuntimeValue::Integer(42))
    );
}