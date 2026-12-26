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
    ActionPreparationError,
    NativeAction,
    PreparedOperation,
};

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::content::defs::action::ActionDef;

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::time::SimulationTick;

use crate::ripper::core::schema::{
    PayloadSchema,
    SchemaField,
    ValueType,
};

use crate::ripper::payload::{
    Payload,
    RuntimeValue,
};

use crate::ripper::simulation::{
    Simulation,
    StepSelection,
    ResolutionBatch,
    ActionVocabularyProvider,
    AttemptResolutionError,
    AttemptPreparationError,
    resolve_selection,
    prepare_batch,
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

fn resolve_all(
    simulation: &Simulation,
    provider: &dyn ActionVocabularyProvider,
) -> ResolutionBatch {
    let batch = simulation.pending_batch().unwrap();

    let selection = StepSelection::new(
        &batch,
        batch.attempts().iter().map(|attempt| attempt.id()),
    )
    .unwrap();

    resolve_selection(
        simulation.world(),
        &selection,
        provider,
    )
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn batch_preparation_preserves_order_and_failures() {
    let mut simulation = test_simulation();

    let actor = test_actor();

    let valid = ActionRequest::new(
        actor,
        ActionCode::new(1),
    );

    let unbound = ActionRequest::new(
        actor,
        ActionCode::new(99),
    );

    let invalid = ActionRequest::with_parameters(
        actor,
        ActionCode::new(1),
        Payload::new([
            ("unexpected", RuntimeValue::Integer(42)),
        ])
        .unwrap(),
    );

    let first = simulation
        .submit_action(valid.clone())
        .unwrap();

    let second = simulation
        .submit_action(unbound.clone())
        .unwrap();

    let third = simulation
        .submit_action(invalid.clone())
        .unwrap();

    let fourth = simulation
        .submit_action(valid)
        .unwrap();

    let resolved = resolve_all(
        &simulation,
        &test_vocabulary(),
    );

    let prepared = prepare_batch(
        simulation.world().registry(),
        resolved,
    );

    let results = prepared.results();

    assert_eq!(results.len(), 4);

    // First attempt successfully prepared.
    let success = results[0].as_ref().unwrap();

    assert_eq!(success.id(), first);

    assert_eq!(
        success.stage().operation(),
        &PreparedOperation::Native(NativeAction::Wait)
    );

    // Previous resolution failure is preserved.
    let failure = results[1].as_ref().unwrap_err();

    assert_eq!(failure.id(), second);

    assert_eq!(
        failure.stage(),
        &AttemptPreparationError::Resolution(
            AttemptResolutionError::Resolution(
                ActionResolutionError::UnboundCode {
                    request: unbound,
                }
            )
        )
    );

    // A new preparation failure is preserved.
    let failure = results[2].as_ref().unwrap_err();

    assert_eq!(failure.id(), third);

    let AttemptPreparationError::Preparation(error) =
        failure.stage()
    else {
        panic!("expected preparation failure");
    };

    assert_eq!(&error.request, &invalid);

    assert_eq!(
        error.error,
        ActionPreparationError::UnexpectedNativeParameters
    );

    // Processing continues after both failures.
    assert_eq!(
        results[3].as_ref().unwrap().id(),
        fourth
    );

    // Nothing has been committed.
    assert_eq!(simulation.pending_attempts().len(), 4);
    assert!(simulation.event_log().is_empty());

    assert_eq!(
        simulation.tick(),
        SimulationTick::ZERO
    );
}

#[test]
fn batch_preparation_shares_defined_action_payload() {
    let schema = PayloadSchema::new([
        SchemaField::new(
            "amount",
            ValueType::Integer,
        )
        .unwrap(),
    ])
    .unwrap();

    let registry = Registry::new(RegistryDefs {
        actions: vec![
            ActionDef::new(
                String::from("test:transfer"),
                schema,
            ),
        ],
        ..Default::default()
    });

    let def_id = registry
        .id_of::<ActionDef>("test:transfer")
        .unwrap();

    let mut simulation = Simulation::new(
        World::new(Arc::new(registry))
    );

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(7),
            ActionIntent::Invoke { def_id },
        ),
    ])
    .unwrap();

    let parameters = Payload::new([
        ("amount", RuntimeValue::Integer(42)),
    ])
    .unwrap();

    let id = simulation.submit_action(
        ActionRequest::with_parameters(
            test_actor(),
            ActionCode::new(7),
            parameters,
        )
    )
    .unwrap();

    let resolved = resolve_all(
        &simulation,
        &vocabulary,
    );

    let prepared = prepare_batch(
        simulation.world().registry(),
        resolved,
    );

    let attempt = prepared.results()[0]
        .as_ref()
        .unwrap();

    assert_eq!(attempt.id(), id);

    let PreparedOperation::Defined(action) =
        attempt.stage().operation()
    else {
        panic!("expected defined action");
    };

    assert_eq!(action.def_id(), def_id);

    let original = simulation.pending_attempts()[0]
        .stage()
        .parameters();

    assert_eq!(action.parameters(), original);

    assert!(std::ptr::eq(
        original.get("amount").unwrap(),
        action.parameters().get("amount").unwrap(),
    ));
}

//-----------------------------------------------------
// Test provider: NoVocabulary
//-----------------------------------------------------

struct NoVocabulary;

impl ActionVocabularyProvider for NoVocabulary {
    fn vocabulary_for<'a>(
        &'a self,
        _world: &'a World,
        _actor: EntityId,
    ) -> Option<&'a ActionVocabulary> {
        None
    }
}

#[test]
fn preparation_preserves_missing_vocabulary_failure() {
    let mut simulation = test_simulation();

    let request = ActionRequest::new(
        test_actor(),
        ActionCode::new(7),
    );

    let id = simulation
        .submit_action(request.clone())
        .unwrap();

    let resolved = resolve_all(
        &simulation,
        &NoVocabulary,
    );

    let prepared = prepare_batch(
        simulation.world().registry(),
        resolved,
    );

    let failure = prepared.results()[0]
        .as_ref()
        .unwrap_err();

    assert_eq!(failure.id(), id);

    assert_eq!(
        failure.stage(),
        &AttemptPreparationError::Resolution(
            AttemptResolutionError::MissingVocabulary {
                request,
            }
        )
    );
}

#[test]
fn preparation_supports_empty_resolution_batch() {
    let simulation = test_simulation();

    let resolved = resolve_all(
        &simulation,
        &test_vocabulary(),
    );

    let prepared = prepare_batch(
        simulation.world().registry(),
        resolved,
    );

    assert!(prepared.results().is_empty());

    assert_eq!(
        prepared.target_tick(),
        SimulationTick::new(1)
    );
}

