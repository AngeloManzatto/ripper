//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::actions::{
    ActionBinding,
    ActionCode,
    ActionIntent,
    ActionRequest,
    ActionVocabulary,
    ActionResolutionError,
};

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::time::SimulationTick;

use crate::ripper::payload::{
    Payload,
    RuntimeValue,
};

use crate::ripper::simulation::{
    Simulation,
    StepSelection,
    ActionVocabularyProvider,
    AttemptResolutionError,
    resolve_selection,
};

use crate::ripper::world::ids::EntityId;
use crate::ripper::world::world::World;

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn test_simulation() -> Simulation {
    let registry = Arc::new(
        Registry::new(RegistryDefs::default())
    );

    Simulation::new(World::new(registry))
}

fn test_actor() -> EntityId {
    let mut authority = NamespaceAuthority::new();

    EntityId::new(
        authority.allocate().unwrap().id(),
        0,
    )
}

fn test_vocabulary() -> ActionVocabulary {
    ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(1),
            ActionIntent::Wait,
        ),
    ])
    .unwrap()
}

//-----------------------------------------------------
// Test vocabulary provider
//-----------------------------------------------------

struct SingleActorVocabulary {
    actor: EntityId,
    vocabulary: ActionVocabulary,
}

impl ActionVocabularyProvider for SingleActorVocabulary {
    fn vocabulary_for<'a>(
        &'a self,
        _world: &'a World,
        actor: EntityId,
    ) -> Option<&'a ActionVocabulary> {
        if actor == self.actor {
            Some(&self.vocabulary)
        } else {
            None
        }
    }
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn resolution_processes_only_selected_attempts() {
    let mut simulation = test_simulation();

    let actor = test_actor();

    let first = simulation
        .submit_action(
            ActionRequest::new(actor, ActionCode::new(1))
        )
        .unwrap();

    let second = simulation
        .submit_action(
            ActionRequest::new(actor, ActionCode::new(99))
        )
        .unwrap();

    let third = simulation
        .submit_action(
            ActionRequest::new(actor, ActionCode::new(1))
        )
        .unwrap();

    let batch = simulation.pending_batch().unwrap();

    let selection = StepSelection::new(
        &batch,
        [first, third],
    )
    .unwrap();

    let vocabulary = test_vocabulary();

    let resolved = resolve_selection(
        simulation.world(),
        &selection,
        &vocabulary,
    );

    assert_eq!(
        resolved.target_tick(),
        SimulationTick::new(1)
    );

    assert_eq!(resolved.results().len(), 2);

    assert_eq!(
        resolved.results()[0].as_ref().unwrap().id(),
        first
    );

    assert_eq!(
        resolved.results()[1].as_ref().unwrap().id(),
        third
    );

    // All original requests remain pending.
    assert_eq!(simulation.pending_attempts().len(), 3);
    assert_eq!(simulation.pending_attempts()[1].id(), second);

    assert_eq!(
        simulation.tick(),
        SimulationTick::ZERO
    );

    assert!(simulation.event_log().is_empty());
}

#[test]
fn resolution_preserves_individual_successes_and_failures() {
    let mut simulation = test_simulation();

    let actor = test_actor();
    let other_actor = test_actor();

    let provider = SingleActorVocabulary {
        actor,
        vocabulary: test_vocabulary(),
    };

    let valid = ActionRequest::new(
        actor,
        ActionCode::new(1),
    );

    let unbound = ActionRequest::new(
        actor,
        ActionCode::new(99),
    );

    let missing = ActionRequest::new(
        other_actor,
        ActionCode::new(1),
    );

    let first = simulation
        .submit_action(valid.clone())
        .unwrap();

    let second = simulation
        .submit_action(unbound.clone())
        .unwrap();

    let third = simulation
        .submit_action(missing.clone())
        .unwrap();

    let fourth = simulation
        .submit_action(valid)
        .unwrap();

    let batch = simulation.pending_batch().unwrap();

    let selection = StepSelection::new(
        &batch,
        [first, second, third, fourth],
    )
    .unwrap();

    let resolved = resolve_selection(
        simulation.world(),
        &selection,
        &provider,
    );

    let results = resolved.results();

    assert_eq!(results.len(), 4);

    assert_eq!(
        results[0].as_ref().unwrap().id(),
        first
    );

    let failure = results[1].as_ref().unwrap_err();

    assert_eq!(failure.id(), second);

    assert_eq!(
        failure.stage(),
        &AttemptResolutionError::Resolution(
            ActionResolutionError::UnboundCode {
                request: unbound,
            }
        )
    );

    let failure = results[2].as_ref().unwrap_err();

    assert_eq!(failure.id(), third);

    assert_eq!(
        failure.stage(),
        &AttemptResolutionError::MissingVocabulary {
            request: missing,
        }
    );

    // Earlier failures do not prevent later resolution.
    assert_eq!(
        results[3].as_ref().unwrap().id(),
        fourth
    );

    assert_eq!(simulation.pending_attempts().len(), 4);
}

#[test]
fn batch_resolution_shares_pending_request_payload() {
    let mut simulation = test_simulation();

    let parameters = Payload::new([
        ("example", RuntimeValue::Integer(42)),
    ])
    .unwrap();

    let request = ActionRequest::with_parameters(
        test_actor(),
        ActionCode::new(1),
        parameters,
    );

    let id = simulation.submit_action(request).unwrap();

    let batch = simulation.pending_batch().unwrap();

    let selection = StepSelection::new(
        &batch,
        [id],
    )
    .unwrap();

    let resolved = resolve_selection(
        simulation.world(),
        &selection,
        &test_vocabulary(),
    );

    let original = simulation.pending_attempts()[0]
        .stage()
        .parameters()
        .get("example")
        .unwrap();

    let processed = resolved.results()[0]
        .as_ref()
        .unwrap()
        .stage()
        .request()
        .parameters()
        .get("example")
        .unwrap();

    assert!(std::ptr::eq(original, processed));
}

#[test]
fn resolution_supports_empty_selection() {
    let simulation = test_simulation();

    let batch = simulation.pending_batch().unwrap();

    let selection = StepSelection::new(
        &batch,
        [],
    )
    .unwrap();

    let resolved = resolve_selection(
        simulation.world(),
        &selection,
        &test_vocabulary(),
    );

    assert!(resolved.results().is_empty());

    assert_eq!(
        resolved.target_tick(),
        SimulationTick::new(1)
    );
}

