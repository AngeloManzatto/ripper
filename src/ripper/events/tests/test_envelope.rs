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
    EventIdAllocator,
    EventStamp,
    EventMetadata,
    EventEnvelope,
};

use crate::ripper::world::ids::{
    EntityId,
    LevelId,
};

use crate::ripper::world::components::location::Location;

use crate::ripper::actions::ActionAttemptId;

use crate::ripper::events::{
    EventCause,
};

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn test_event() -> DomainEvent {
    let mut authority = NamespaceAuthority::new();

    let entity_namespace =
        authority.allocate().unwrap().id();

    let level_namespace =
        authority.allocate().unwrap().id();

    let entity = EntityId::new(entity_namespace, 0);
    let level = LevelId::new(level_namespace, 0);

    let origin = Location::new(
        level,
        Position::new(0, 0),
    );

    let destination = Location::new(
        level,
        Position::new(0, 1),
    );

    DomainEvent::Native(
        NativeEvent::EntityRelocated(
            EntityRelocated::new(
                entity,
                origin,
                destination,
            )
            .unwrap(),
        ),
    )
}

fn test_metadata() -> EventMetadata {
    let mut authority = NamespaceAuthority::new();

    let mut allocator = EventIdAllocator::new(
        authority.allocate().unwrap(),
    );

    EventMetadata::new(
        allocator.allocate().unwrap(),
        EventStamp::new(
            SimulationTick::new(42),
            0,
        ),
    )
}

fn test_causal_metadata() -> (
    EventMetadata,
    [EventCause; 2],
) {
    let mut authority = NamespaceAuthority::new();

    let action_namespace =
        authority.allocate().unwrap().id();

    let mut event_allocator = EventIdAllocator::new(
        authority.allocate().unwrap(),
    );

    let parent_event = event_allocator.allocate().unwrap();
    let child_event = event_allocator.allocate().unwrap();

    let action = EventCause::ActionAttempt(
        ActionAttemptId::new(action_namespace, 0),
    );

    let event = EventCause::Event(parent_event);

    let metadata = EventMetadata::with_causes(
        child_event,
        EventStamp::new(
            SimulationTick::new(42),
            1,
        ),
        [action, event, event],
    );

    (metadata, [action, event])
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn event_metadata_preserves_identity_and_stamp() {
    let mut authority = NamespaceAuthority::new();

    let mut allocator = EventIdAllocator::new(
        authority.allocate().unwrap(),
    );

    let id = allocator.allocate().unwrap();

    let stamp = EventStamp::new(
        SimulationTick::new(42),
        3,
    );

    let metadata = EventMetadata::new(id, stamp);

    assert_eq!(metadata.id(), id);
    assert_eq!(metadata.stamp(), stamp);
    assert!(metadata.causes().is_empty());

}

#[test]
fn event_envelope_preserves_metadata_and_event() {
    let metadata = test_metadata();
    let event = test_event();

    let envelope = EventEnvelope::new(
        metadata.clone(),
        event.clone(),
    );

    assert_eq!(envelope.metadata(), &metadata);
    assert_eq!(envelope.event(), &event);
}

#[test]
fn identical_events_can_have_distinct_identities() {
    let mut authority = NamespaceAuthority::new();

    let mut allocator = EventIdAllocator::new(
        authority.allocate().unwrap(),
    );

    let tick = SimulationTick::new(42);

    let first_metadata = EventMetadata::new(
        allocator.allocate().unwrap(),
        EventStamp::new(tick, 0),
    );

    let second_metadata = EventMetadata::new(
        allocator.allocate().unwrap(),
        EventStamp::new(tick, 1),
    );

    let event = test_event();

    let first = EventEnvelope::new(
        first_metadata,
        event.clone(),
    );

    let second = EventEnvelope::new(
        second_metadata,
        event,
    );

    assert_eq!(first.event(), second.event());

    assert_ne!(
        first.metadata().id(),
        second.metadata().id()
    );

    assert_ne!(first, second);
}

#[test]
fn event_envelope_can_transfer_ownership_of_its_parts() {
    let metadata = test_metadata();
    let event = test_event();

    let envelope = EventEnvelope::new(
        metadata.clone(),
        event.clone(),
    );

    let (recovered_metadata, recovered_event) =
        envelope.into_parts();

    assert_eq!(recovered_metadata, metadata);
    assert_eq!(recovered_event, event);
}

#[test]
fn event_metadata_preserves_distinct_causes() {
    let (metadata, [action, event]) =
        test_causal_metadata();

    assert_eq!(metadata.causes().len(), 2);

    assert!(metadata.causes().contains(&action));
    assert!(metadata.causes().contains(&event));
}

#[test]
fn causal_reference_order_does_not_affect_metadata_equality() {
    let (first, [action, event]) =
        test_causal_metadata();

    let second = EventMetadata::with_causes(
        first.id(),
        first.stamp(),
        [event, action],
    );

    assert_eq!(first, second);
}

#[test]
fn event_envelope_preserves_causal_metadata() {
    let (metadata, [action, parent_event]) =
        test_causal_metadata();

    let event = test_event();

    let envelope = EventEnvelope::new(
        metadata.clone(),
        event.clone(),
    );

    assert!(
        envelope.metadata().causes().contains(&action)
    );

    assert!(
        envelope.metadata().causes().contains(&parent_event)
    );

    let (recovered_metadata, recovered_event) =
        envelope.into_parts();

    assert_eq!(recovered_metadata, metadata);
    assert_eq!(recovered_event, event);
}