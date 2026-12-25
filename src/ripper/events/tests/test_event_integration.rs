//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeSet;

use crate::ripper::actions::{
    ActionAttemptId,
    ActionAttemptIdAllocator,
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

use crate::ripper::content::defs::event::EventDef;

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::{Position, Offset};
use crate::ripper::core::time::SimulationTick;

use crate::ripper::core::schema::{
    PayloadSchema,
    SchemaField,
    ValueType,
};

use crate::ripper::events::{
    DomainEvent,
    NativeEvent,
    DefinedEvent,
    EntityRelocated,
    EventCause,
    EventLog,
    EventStamp,
};

use crate::ripper::payload::{
    Payload,
    RuntimeValue,
};

use crate::ripper::world::ids::{
    EntityId,
    LevelId,
};

use crate::ripper::world::components::location::Location;

//-----------------------------------------------------
// Fixture
//-----------------------------------------------------

struct Fixture {
    registry: Registry,
    log: EventLog,
    attempt: ActionAttemptId,
    actor: EntityId,
    origin: Location,
    destination: Location,
}

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn test_fixture() -> Fixture {
    let schema = PayloadSchema::new([
        SchemaField::new("actor", ValueType::EntityId).unwrap(),
        SchemaField::new("destination", ValueType::Location).unwrap(),
        SchemaField::new("completed", ValueType::Boolean).unwrap(),
    ])
    .unwrap();

    let registry = Registry::new(RegistryDefs {
        events: vec![
            EventDef::new(
                String::from("test:movement_report"),
                schema,
            ),
        ],
        ..Default::default()
    });

    let mut authority = NamespaceAuthority::new();

    let log = EventLog::new(
        authority.allocate().unwrap(),
    );

    let mut attempt_allocator = ActionAttemptIdAllocator::new(
        authority.allocate().unwrap(),
    );

    let attempt = attempt_allocator.allocate().unwrap();

    let actor = EntityId::new(
        authority.allocate().unwrap().id(),
        0,
    );

    let level = LevelId::new(
        authority.allocate().unwrap().id(),
        0,
    );

    let origin = Location::new(
        level,
        Position::new(0, 0),
    );

    let destination = Location::new(
        level,
        Position::new(0, 1),
    );

    Fixture {
        registry,
        log,
        attempt,
        actor,
        origin,
        destination,
    }
}

fn prepare_movement(
    registry: &Registry,
    actor: EntityId,
) -> PreparedAction {
    let code = ActionCode::new(7);

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            code,
            ActionIntent::Move {
                offset: Offset::new(0, 1),
            },
        ),
    ])
    .unwrap();

    let request = ActionRequest::new(actor, code);

    let resolved = resolve_action(
        &vocabulary,
        request,
    )
    .unwrap();

    prepare_action(registry, resolved).unwrap()
}

fn movement_report(
    registry: &Registry,
    actor: EntityId,
    destination: Location,
    completed: bool,
) -> DomainEvent {
    let def_id = registry
        .id_of::<EventDef>("test:movement_report")
        .unwrap();

    let payload = Payload::new([
        ("actor", RuntimeValue::EntityId(actor)),
        ("destination", RuntimeValue::Location(destination)),
        ("completed", RuntimeValue::Boolean(completed)),
    ])
    .unwrap();

    DomainEvent::Defined(
        DefinedEvent::new(
            registry,
            def_id,
            payload,
        )
        .unwrap(),
    )
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn completed_action_supports_causal_event_chain() {
    let mut fixture = test_fixture();

    let prepared = prepare_movement(
        &fixture.registry,
        fixture.actor,
    );

    // Represents a simulated successful evaluation.
    let outcome = ActionOutcome::new(
        prepared,
        ActionOutcomeStatus::Completed,
    );

    assert_eq!(
        outcome.status(),
        &ActionOutcomeStatus::Completed
    );

    assert_eq!(outcome.action().actor(), fixture.actor);

    let tick = SimulationTick::new(42);

    let movement = DomainEvent::Native(
        NativeEvent::EntityRelocated(
            EntityRelocated::new(
                fixture.actor,
                fixture.origin,
                fixture.destination,
            )
            .unwrap(),
        ),
    );

    let movement_id = fixture.log.record_with_causes(
        tick,
        movement.clone(),
        [EventCause::ActionAttempt(fixture.attempt)],
    )
    .unwrap();

    let report = movement_report(
        &fixture.registry,
        fixture.actor,
        fixture.destination,
        true,
    );

    let report_id = fixture.log.record_with_causes(
        tick,
        report.clone(),
        [EventCause::Event(movement_id)],
    )
    .unwrap();

    let movement_record =
        fixture.log.get(movement_id).unwrap();

    let report_record =
        fixture.log.get(report_id).unwrap();

    assert_eq!(fixture.log.len(), 2);

    assert_eq!(movement_record.event(), &movement);
    assert_eq!(report_record.event(), &report);

    assert_eq!(
        movement_record.metadata().stamp(),
        EventStamp::new(tick, 0)
    );

    assert_eq!(
        report_record.metadata().stamp(),
        EventStamp::new(tick, 1)
    );

    assert_eq!(
        movement_record.metadata().causes(),
        &BTreeSet::from([
            EventCause::ActionAttempt(fixture.attempt),
        ])
    );

    assert_eq!(
        report_record.metadata().causes(),
        &BTreeSet::from([
            EventCause::Event(movement_id),
        ])
    );
}

#[test]
fn rejected_action_supports_reporting_without_relocation() {
    let mut fixture = test_fixture();

    let prepared = prepare_movement(
        &fixture.registry,
        fixture.actor,
    );

    let evidence = Payload::new([
        (
            "destination",
            RuntimeValue::Location(fixture.destination),
        ),
    ])
    .unwrap();

    let rejection = ActionRejection::new(
        "test:movement_constraint",
        "test:destination_blocked",
        evidence,
    );

    // Represents a simulated rule rejection.
    let outcome = ActionOutcome::new(
        prepared,
        ActionOutcomeStatus::Rejected(rejection.clone()),
    );

    assert_eq!(
        outcome.status(),
        &ActionOutcomeStatus::Rejected(rejection)
    );

    assert_eq!(outcome.action().actor(), fixture.actor);

    let tick = SimulationTick::new(42);

    let report = movement_report(
        &fixture.registry,
        fixture.actor,
        fixture.destination,
        false,
    );

    let report_id = fixture.log.record_with_causes(
        tick,
        report.clone(),
        [EventCause::ActionAttempt(fixture.attempt)],
    )
    .unwrap();

    let record = fixture.log.get(report_id).unwrap();

    assert_eq!(fixture.log.len(), 1);
    assert_eq!(record.event(), &report);

    assert!(matches!(
        record.event(),
        DomainEvent::Defined(_)
    ));

    assert_eq!(
        record.metadata().stamp(),
        EventStamp::new(tick, 0)
    );

    assert_eq!(
        record.metadata().causes(),
        &BTreeSet::from([
            EventCause::ActionAttempt(fixture.attempt),
        ])
    );
}

