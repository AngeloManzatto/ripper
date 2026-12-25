//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::payload::{
    Payload,
    RuntimeValue,
};

use crate::ripper::actions::{
    ActionBinding,
    ActionCode,
    ActionIntent,
    ActionRequest,
    ActionVocabulary,
    ActionOutcome,
    ActionOutcomeStatus,
    ActionRejection,
    PreparedAction,
    resolve_action,
    prepare_action,
};

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::Offset;

use crate::ripper::world::ids::EntityId;

//-----------------------------------------------------
// Test helper
//-----------------------------------------------------

fn test_prepared_action(intent: ActionIntent) -> PreparedAction {
    let mut authority = NamespaceAuthority::new();

    let namespace = authority.allocate().unwrap().id();

    let actor = EntityId::new(namespace, 0);

    let registry = Registry::new(RegistryDefs::default());

    let code = ActionCode::new(7);

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(code, intent),
    ])
    .unwrap();

    let request = ActionRequest::new(actor, code);

    let resolved = resolve_action(&vocabulary, request).unwrap();

    prepare_action(&registry, resolved).unwrap()
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn completed_outcome_preserves_prepared_action() {
    let action = test_prepared_action(ActionIntent::Wait);

    let outcome = ActionOutcome::new(
        action.clone(),
        ActionOutcomeStatus::Completed,
    );

    assert_eq!(outcome.action(), &action);

    assert_eq!(
        outcome.status(),
        &ActionOutcomeStatus::Completed
    );
}

#[test]
fn rejected_outcome_preserves_prepared_action() {
    let action = test_prepared_action(ActionIntent::Move {
        offset: Offset::new(0, 2),
    });

    let evidence = Payload::new([
        ("requested_distance", RuntimeValue::Integer(2)),
        ("allowed_distance", RuntimeValue::Integer(1)),
    ])
    .unwrap();

    let rejection = ActionRejection::new(
        "base:movement_range",
        "base:out_of_range",
        evidence,
    );

    let outcome = ActionOutcome::new(
        action.clone(),
        ActionOutcomeStatus::Rejected(rejection.clone()),
    );

    assert_eq!(outcome.action(), &action);

    assert_eq!(
        outcome.status(),
        &ActionOutcomeStatus::Rejected(rejection)
    );
}

#[test]
fn outcome_can_transfer_ownership_of_its_parts() {
    let action = test_prepared_action(ActionIntent::Wait);

    let outcome = ActionOutcome::new(
        action.clone(),
        ActionOutcomeStatus::Completed,
    );

    let (recovered_action, status) = outcome.into_parts();

    assert_eq!(recovered_action, action);

    assert_eq!(status, ActionOutcomeStatus::Completed);
}

#[test]
fn rejection_preserves_rule_reason_and_evidence() {
    let evidence = Payload::new([
        ("energy", RuntimeValue::Integer(3)),
    ])
    .unwrap();

    let rejection = ActionRejection::new(
        "experiment:energy_parity",
        "experiment:parity_violation",
        evidence.clone(),
    );

    assert_eq!(
        rejection.source_rule(),
        "experiment:energy_parity"
    );

    assert_eq!(
        rejection.reason_code(),
        "experiment:parity_violation"
    );

    assert_eq!(rejection.evidence(), &evidence);
}