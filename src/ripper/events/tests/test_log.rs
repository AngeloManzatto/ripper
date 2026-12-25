//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::Position;
use crate::ripper::core::time::SimulationTick;

use crate::ripper::events::{
    DomainEvent,
    NativeEvent,
    EntityRelocated,
    EventLog,
    EventRecordError,
    EventStamp,
    EventId
};

use crate::ripper::world::ids::{
    EntityId,
    LevelId,
};

use crate::ripper::world::components::location::Location;
use crate::ripper::actions::ActionAttemptId;
use crate::ripper::events::EventCause;

//-----------------------------------------------------
// Test helper
//-----------------------------------------------------

fn test_log_and_event() -> (EventLog, DomainEvent) {
    let mut authority = NamespaceAuthority::new();

    let log = EventLog::new(
        authority.allocate().unwrap(),
    );

    let entity = EntityId::new(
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

    let event = DomainEvent::Native(
        NativeEvent::EntityRelocated(
            EntityRelocated::new(
                entity,
                origin,
                destination,
            )
            .unwrap(),
        ),
    );

    (log, event)
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn event_log_starts_empty() {
    let (log, _) = test_log_and_event();

    assert!(log.is_empty());
    assert_eq!(log.len(), 0);
    assert!(log.events().is_empty());
}

#[test]
fn event_log_assigns_sequential_stamps_within_tick() {
    let (mut log, event) = test_log_and_event();

    let tick = SimulationTick::new(42);

    let first = log.record(tick, event.clone()).unwrap();
    let second = log.record(tick, event.clone()).unwrap();

    assert_eq!(log.len(), 2);
    assert_ne!(first, second);

    assert_eq!(
        log.events()[0].metadata().stamp(),
        EventStamp::new(tick, 0)
    );

    assert_eq!(
        log.events()[1].metadata().stamp(),
        EventStamp::new(tick, 1)
    );

    assert_eq!(
        log.events()[0].metadata().id(),
        first
    );

    assert_eq!(log.events()[0].event(), &event);
    assert_eq!(log.events()[1].event(), &event);
}

#[test]
fn event_log_resets_sequence_when_tick_advances() {
    let (mut log, event) = test_log_and_event();

    log.record(
        SimulationTick::new(10),
        event.clone(),
    )
    .unwrap();

    log.record(
        SimulationTick::new(10),
        event.clone(),
    )
    .unwrap();

    log.record(
        SimulationTick::new(15),
        event,
    )
    .unwrap();

    assert_eq!(
        log.events()[2].metadata().stamp(),
        EventStamp::new(SimulationTick::new(15), 0)
    );
}

#[test]
fn event_log_rejects_tick_regression_without_consuming_identity() {
    let (mut log, event) = test_log_and_event();

    let tick = SimulationTick::new(42);

    let first = log.record(
        tick,
        event.clone(),
    )
    .unwrap();

    let failure = log.record(
        SimulationTick::new(41),
        event.clone(),
    )
    .unwrap_err();

    assert_eq!(
        failure.error,
        EventRecordError::TickRegression {
            previous: tick,
            attempted: SimulationTick::new(41),
        }
    );

    assert_eq!(failure.event, event);
    assert_eq!(log.len(), 1);

    let second = log.record(
        tick,
        event,
    )
    .unwrap();

    assert_eq!(second.value(), first.value() + 1);

    assert_eq!(
        log.events()[1].metadata().stamp(),
        EventStamp::new(tick, 1)
    );
}

#[test]
fn event_log_finds_recorded_events_by_identity() {
    let (mut log, event) = test_log_and_event();

    let first = log.record(
        SimulationTick::new(42),
        event.clone(),
    )
    .unwrap();

    let second = log.record(
        SimulationTick::new(43),
        event.clone(),
    )
    .unwrap();

    let first_record = log.get(first).unwrap();
    let second_record = log.get(second).unwrap();

    assert_eq!(first_record.metadata().id(), first);
    assert_eq!(second_record.metadata().id(), second);

    assert_eq!(first_record.event(), &event);
    assert_eq!(second_record.event(), &event);

    assert!(log.contains(first));
    assert!(log.contains(second));
}

#[test]
fn event_log_rejects_unknown_event_identities() {
    let (mut log, event) = test_log_and_event();

    let recorded = log.record(
        SimulationTick::new(42),
        event,
    )
    .unwrap();

    let unknown = EventId::new(
        recorded.namespace(),
        recorded.value() + 1,
    );

    assert!(log.get(unknown).is_none());
    assert!(!log.contains(unknown));

    let maximum = EventId::new(
        recorded.namespace(),
        u64::MAX,
    );

    assert!(log.get(maximum).is_none());
}

#[test]
fn event_log_lookup_respects_namespace_isolation() {
    let mut authority = NamespaceAuthority::new();

    let mut first_log = EventLog::new(
        authority.allocate().unwrap(),
    );

    let mut second_log = EventLog::new(
        authority.allocate().unwrap(),
    );

    let (_, event) = test_log_and_event();

    let tick = SimulationTick::new(42);

    let first = first_log.record(
        tick,
        event.clone(),
    )
    .unwrap();

    let second = second_log.record(
        tick,
        event,
    )
    .unwrap();

    assert_eq!(first.value(), second.value());

    assert!(first_log.contains(first));
    assert!(second_log.contains(second));

    assert!(!first_log.contains(second));
    assert!(!second_log.contains(first));
}

#[test]
fn event_log_lookup_respects_authority_isolation() {
    let (mut first_log, first_event) = test_log_and_event();
    let (mut second_log, second_event) = test_log_and_event();

    let tick = SimulationTick::new(42);

    let first = first_log.record(
        tick,
        first_event,
    )
    .unwrap();

    let second = second_log.record(
        tick,
        second_event,
    )
    .unwrap();

    assert_eq!(first.value(), second.value());

    assert_ne!(first, second);

    assert!(first_log.get(second).is_none());
    assert!(second_log.get(first).is_none());
}

#[test]
fn event_log_records_multiple_parent_events() {
    let (mut log, event) = test_log_and_event();

    let first = log.record(
        SimulationTick::new(41),
        event.clone(),
    )
    .unwrap();

    let second = log.record(
        SimulationTick::new(42),
        event.clone(),
    )
    .unwrap();

    let child = log.record_with_causes(
        SimulationTick::new(42),
        event,
        [
            EventCause::Event(first),
            EventCause::Event(second),
            EventCause::Event(first),
        ],
    )
    .unwrap();

    let metadata = log.get(child).unwrap().metadata();

    assert_eq!(metadata.causes().len(), 2);

    assert!(
        metadata.causes().contains(
            &EventCause::Event(first)
        )
    );

    assert!(
        metadata.causes().contains(
            &EventCause::Event(second)
        )
    );

    assert_eq!(
        metadata.stamp(),
        EventStamp::new(SimulationTick::new(42), 1)
    );

    assert_eq!(log.len(), 3);
}

#[test]
fn event_log_rejects_unrecorded_parent_without_consuming_identity() {
    let (mut log, event) = test_log_and_event();

    let tick = SimulationTick::new(42);

    let first = log.record(
        tick,
        event.clone(),
    )
    .unwrap();

    let unrecorded = EventId::new(
        first.namespace(),
        first.value() + 1,
    );

    let cause = EventCause::Event(unrecorded);

    let failure = log.record_with_causes(
        tick,
        event.clone(),
        [cause],
    )
    .unwrap_err();

    assert_eq!(
        failure.error,
        EventRecordError::UnknownParentEvent {
            parent: unrecorded,
        }
    );

    assert_eq!(failure.tick, tick);
    assert_eq!(failure.event, event);
    assert!(failure.causes.contains(&cause));
    assert_eq!(log.len(), 1);

    let next = log.record(tick, event).unwrap();

    assert_eq!(next, unrecorded);

    assert_eq!(
        log.get(next).unwrap().metadata().stamp(),
        EventStamp::new(tick, 1)
    );
}

#[test]
fn event_log_rejects_parent_from_another_log() {
    let (mut first_log, first_event) =
        test_log_and_event();

    let (mut second_log, second_event) =
        test_log_and_event();

    let tick = SimulationTick::new(42);

    let local = first_log.record(
        tick,
        first_event.clone(),
    )
    .unwrap();

    let foreign = second_log.record(
        tick,
        second_event,
    )
    .unwrap();

    assert_eq!(local.value(), foreign.value());

    let failure = first_log.record_with_causes(
        tick,
        first_event,
        [EventCause::Event(foreign)],
    )
    .unwrap_err();

    assert_eq!(
        failure.error,
        EventRecordError::UnknownParentEvent {
            parent: foreign,
        }
    );

    assert_eq!(first_log.len(), 1);
    assert_eq!(second_log.len(), 1);
}

#[test]
fn event_log_preserves_action_attempt_references() {
    let (mut log, event) = test_log_and_event();

    let mut authority = NamespaceAuthority::new();

    let namespace =
        authority.allocate().unwrap().id();

    let attempt = ActionAttemptId::new(namespace, 0);

    let cause = EventCause::ActionAttempt(attempt);

    let id = log.record_with_causes(
        SimulationTick::new(42),
        event,
        [cause],
    )
    .unwrap();

    let metadata = log.get(id).unwrap().metadata();

    assert_eq!(metadata.causes().len(), 1);
    assert!(metadata.causes().contains(&cause));
}