//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeSet;

use super::{
    DomainEvent,
    EventId,
    EventStamp,
};

use super::EventCause;

//-----------------------------------------------------
// EventMetadata
//-----------------------------------------------------

/// Contextual information associated with an individual
/// occurrence of a domain event.
///
/// Preserves its identity, chronological position and
/// recorded causal references.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EventMetadata {
    id: EventId,
    stamp: EventStamp,
    causes: BTreeSet<EventCause>,
}

//-----------------------------------------------------
// EventMetadata impl
//-----------------------------------------------------

impl EventMetadata {
    /// Creates event metadata without recorded
    /// causal references.
    pub const fn new(
        id: EventId,
        stamp: EventStamp,
    ) -> Self {
        Self {
            id,
            stamp,
            causes: BTreeSet::new(),
        }
    }

    /// Creates event metadata with causal references.
    ///
    /// Duplicate references are automatically removed.
    pub fn with_causes(
        id: EventId,
        stamp: EventStamp,
        causes: impl IntoIterator<Item = EventCause>,
    ) -> Self {
        Self {
            id,
            stamp,
            causes: causes.into_iter().collect(),
        }
    }

    /// Returns the event's runtime identity.
    pub const fn id(&self) -> EventId {
        self.id
    }

    /// Returns the event's chronological position.
    pub const fn stamp(&self) -> EventStamp {
        self.stamp
    }

    /// Returns the recorded causal references.
    pub fn causes(&self) -> &BTreeSet<EventCause> {
        &self.causes
    }
}

//-----------------------------------------------------
// EventEnvelope
//-----------------------------------------------------

/// Associates a domain event with its runtime metadata.
///
/// Preserves the original event information independently
/// of its identity and chronological position.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EventEnvelope {
    metadata: EventMetadata,
    event: DomainEvent,
}

//-----------------------------------------------------
// EventEnvelope impl
//-----------------------------------------------------

impl EventEnvelope {
    /// Associates an event with its metadata.
    pub fn new(
        metadata: EventMetadata,
        event: DomainEvent,
    ) -> Self {
        Self { metadata, event }
    }

    /// Returns the event metadata.
    pub fn metadata(&self) -> &EventMetadata {
        &self.metadata
    }

    /// Returns the enclosed domain event.
    pub fn event(&self) -> &DomainEvent {
        &self.event
    }

    /// Consumes the envelope and returns its owned parts.
    pub fn into_parts(self) -> (
        EventMetadata,
        DomainEvent,
    ) {
        (self.metadata, self.event)
    }
}