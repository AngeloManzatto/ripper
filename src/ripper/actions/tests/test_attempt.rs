//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::{
    ActionAttempt,
    ActionAttemptIdAllocator,
    ActionBinding,
    ActionCode,
    ActionIntent,
    ActionRequest,
    ActionVocabulary,
    ActionResolutionError,
    ActionPreparationError,
    ActionOutcome,
    ActionOutcomeStatus,
    resolve_action,
    prepare_action,
};

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::core::namespace::NamespaceAuthority;

use crate::ripper::payload::{
    Payload,
    RuntimeValue,
};

use crate::ripper::world::ids::EntityId;

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn test_attempt(
    code: u8,
    parameters: Payload,
) -> ActionAttempt<ActionRequest> {
    let mut authority = NamespaceAuthority::new();

    let mut allocator = ActionAttemptIdAllocator::new(
        authority.allocate().unwrap(),
    );

    let actor = EntityId::new(
        authority.allocate().unwrap().id(),
        0,
    );

    let request = ActionRequest::with_parameters(
        actor,
        ActionCode::new(code),
        parameters,
    );

    ActionAttempt::new(
        allocator.allocate().unwrap(),
        request,
    )
}

fn test_vocabulary() -> ActionVocabulary {
    ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(7),
            ActionIntent::Wait,
        ),
    ])
    .unwrap()
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn action_attempt_preserves_identity_and_stage() {
    let attempt = test_attempt(7, Payload::default());

    let id = attempt.id();
    let request = attempt.stage().clone();

    let (recovered_id, recovered_request) =
        attempt.into_parts();

    assert_eq!(recovered_id, id);
    assert_eq!(recovered_request, request);
}

#[test]
fn action_attempt_preserves_identity_through_all_stages() {
    let registry = Registry::new(RegistryDefs::default());

    let vocabulary = test_vocabulary();

    let attempt = test_attempt(7, Payload::default());

    let id = attempt.id();
    let actor = attempt.stage().actor();

    let resolved = attempt
        .try_map(|request| {
            resolve_action(&vocabulary, request)
        })
        .unwrap();

    assert_eq!(resolved.id(), id);

    let prepared = resolved
        .try_map(|action| {
            prepare_action(&registry, action)
        })
        .unwrap();

    assert_eq!(prepared.id(), id);

    let outcome = prepared.map(|action| {
        ActionOutcome::new(
            action,
            ActionOutcomeStatus::Completed,
        )
    });

    assert_eq!(outcome.id(), id);

    assert_eq!(
        outcome.stage().status(),
        &ActionOutcomeStatus::Completed
    );

    assert_eq!(
        outcome.stage().action().actor(),
        actor
    );
}

#[test]
fn resolution_failure_preserves_attempt_identity() {
    let vocabulary = test_vocabulary();

    let attempt = test_attempt(99, Payload::default());

    let id = attempt.id();
    let request = attempt.stage().clone();

    let failure = attempt
        .try_map(|request| {
            resolve_action(&vocabulary, request)
        })
        .unwrap_err();

    assert_eq!(failure.id(), id);

    assert_eq!(
        failure.stage(),
        &ActionResolutionError::UnboundCode {
            request,
        }
    );
}

#[test]
fn preparation_failure_preserves_attempt_identity() {
    let registry = Registry::new(RegistryDefs::default());

    let vocabulary = test_vocabulary();

    let parameters = Payload::new([
        ("unexpected", RuntimeValue::Integer(42)),
    ])
    .unwrap();

    let attempt = test_attempt(7, parameters);

    let id = attempt.id();
    let request = attempt.stage().clone();

    let resolved = attempt
        .try_map(|request| {
            resolve_action(&vocabulary, request)
        })
        .unwrap();

    let failure = resolved
        .try_map(|action| {
            prepare_action(&registry, action)
        })
        .unwrap_err();

    assert_eq!(failure.id(), id);

    assert_eq!(
        &failure.stage().request,
        &request
    );

    assert_eq!(
        failure.stage().error,
        ActionPreparationError::UnexpectedNativeParameters
    );
}

