//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::payload::{Payload, RuntimeValue};
use crate::ripper::actions::{
    ActionBinding, ActionCode, ActionIntent, ActionRequest, ActionResolutionError,
    ActionVocabulary, resolve_action,
};

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::Offset;
use crate::ripper::world::ids::EntityId;
use crate::ripper::content::ids::ActionDefId;

//-----------------------------------------------------
// Test helper
//-----------------------------------------------------

fn test_request(code: u8) -> ActionRequest {
    let mut authority = NamespaceAuthority::new();

    let namespace = authority.allocate().unwrap().id();

    let actor = EntityId::new(namespace, 0);

    ActionRequest::new(actor, ActionCode::new(code))
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn resolution_preserves_request_and_intent() {
    let request = test_request(7);

    let intent = ActionIntent::Move {
        offset: Offset::new(0, 1),
    };

    let vocabulary = ActionVocabulary::new([ActionBinding::new(request.code(), intent)]).unwrap();

    let resolved = resolve_action(&vocabulary, request.clone()).unwrap();

    assert_eq!(resolved.request(), &request);
    assert_eq!(resolved.intent(), intent);
}

#[test]
fn resolution_rejects_unbound_action_code() {
    let request = test_request(42);

    let vocabulary =
        ActionVocabulary::new([ActionBinding::new(ActionCode::new(7), ActionIntent::Wait)])
            .unwrap();

    let result = resolve_action(&vocabulary, request.clone());

    assert_eq!(result, Err(ActionResolutionError::UnboundCode { request }));
}

#[test]
fn resolution_rejects_action_in_empty_vocabulary() {
    let request = test_request(0);

    let vocabulary = ActionVocabulary::new([]).unwrap();

    let result = resolve_action(&vocabulary, request.clone());

    assert_eq!(result, Err(ActionResolutionError::UnboundCode { request }));
}

#[test]
fn resolution_depends_on_selected_vocabulary() {
    let request = test_request(1);

    let movement = ActionIntent::Move {
        offset: Offset::new(1, 0),
    };

    let vocabulary_a =
        ActionVocabulary::new([ActionBinding::new(request.code(), ActionIntent::Wait)]).unwrap();

    let vocabulary_b =
        ActionVocabulary::new([ActionBinding::new(request.code(), movement)]).unwrap();

    let first = resolve_action(
        &vocabulary_a,
        request.clone(),
    ).unwrap();

    let second = resolve_action(
        &vocabulary_b,
        request,
    ).unwrap();

    assert_eq!(first.request(), second.request());

    assert_eq!(first.intent(), ActionIntent::Wait);
    assert_eq!(second.intent(), movement);

    assert_ne!(first, second);
}

#[test]
fn resolution_preserves_original_action_aliases() {
    let first_request = test_request(10);

    let second_request = ActionRequest::new(first_request.actor(), ActionCode::new(20));

    let intent = ActionIntent::Move {
        offset: Offset::new(0, -1),
    };

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(first_request.code(), intent),
        ActionBinding::new(second_request.code(), intent),
    ])
    .unwrap();

    let first = resolve_action(&vocabulary, first_request.clone()).unwrap();

    let second = resolve_action(&vocabulary, second_request.clone()).unwrap();

    assert_eq!(first.intent(), second.intent());

    assert_eq!(first.request(), &first_request);
    assert_eq!(second.request(), &second_request);

    assert_ne!(first, second);
}

#[test]
fn action_resolution_preserves_defined_intentions() {
    let mut authority = NamespaceAuthority::new();
    let namespace = authority.allocate().unwrap().id();

    let actor = EntityId::new(namespace, 0);
    let code = ActionCode::new(5);

    let intent = ActionIntent::Invoke {
        def_id: ActionDefId::new(0),
    };

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(code, intent),
    ]).unwrap();

    let request = ActionRequest::new(actor, code);

    let resolved = resolve_action(
        &vocabulary,
        request.clone(),
    ).unwrap();

    assert_eq!(resolved.request(), &request);
    assert_eq!(resolved.intent(), intent);
}

#[test]
fn action_resolution_preserves_runtime_parameters() {
    let mut authority = NamespaceAuthority::new();
    let namespace = authority.allocate().unwrap().id();

    let actor = EntityId::new(namespace, 0);
    let code = ActionCode::new(5);

    let intent = ActionIntent::Invoke {
        def_id: ActionDefId::new(0),
    };

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(code, intent),
    ]).unwrap();

    let parameters = Payload::new([
        ("amount", RuntimeValue::Integer(42)),
    ]).unwrap();

    let request = ActionRequest::with_parameters(
        actor,
        code,
        parameters,
    );

    let resolved = resolve_action(
        &vocabulary,
        request,
    ).unwrap();

    assert_eq!(resolved.intent(), intent);

    assert_eq!(
        resolved.request().parameters().get("amount"),
        Some(&RuntimeValue::Integer(42))
    );
}

#[test]
fn unbound_action_preserves_its_original_request() {
    let mut authority = NamespaceAuthority::new();
    let namespace = authority.allocate().unwrap().id();

    let actor = EntityId::new(namespace, 0);

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(0),
            ActionIntent::Wait,
        ),
    ]).unwrap();

    let parameters = Payload::new([
        ("amount", RuntimeValue::Integer(42)),
    ]).unwrap();

    let request = ActionRequest::with_parameters(
        actor,
        ActionCode::new(7),
        parameters,
    );

    let result = resolve_action(
        &vocabulary,
        request.clone(),
    );

    assert_eq!(
        result,
        Err(ActionResolutionError::UnboundCode {
            request,
        })
    );
}