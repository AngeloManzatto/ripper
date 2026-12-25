//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeSet;

use crate::ripper::core::namespace::NamespaceToken;
use crate::ripper::core::time::SimulationTick;

use super::{
    DomainEvent,
    EventId,
    EventIdAllocator,
    EventStamp,
    EventMetadata,
    EventEnvelope,
};

use super::EventCause;

//-----------------------------------------------------
// EventRecordError
//-----------------------------------------------------

/// Describes why an event could not be recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventRecordError {
    TickRegression {
        previous: SimulationTick,
        attempted: SimulationTick,
    },
    SequenceExhausted,
    IdentityExhausted,
    UnknownParentEvent {
        parent: EventId,
    },
}
//-----------------------------------------------------
// EventRecordFailure
//-----------------------------------------------------

/// Preserves an unrecorded event together with the
/// reason its recording failed.
//-----------------------------------------------------
// EventRecordFailure
//-----------------------------------------------------

/// Preserves the information associated with an
/// unsuccessful event recording attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventRecordFailure {
    pub tick: SimulationTick,
    pub event: DomainEvent,
    pub causes: BTreeSet<EventCause>,
    pub error: EventRecordError,
}

//-----------------------------------------------------
// EventLog
//-----------------------------------------------------

/// Append-only chronological collection of domain events.
///
/// Owns event identity allocation and assigns sequence
/// numbers within simulation ticks.
pub struct EventLog {
    allocator: EventIdAllocator,
    events: Vec<EventEnvelope>,
}

//-----------------------------------------------------
// EventLog impl
//-----------------------------------------------------

impl EventLog {
    /// Creates an empty event log in its assigned namespace.
    pub fn new(token: NamespaceToken) -> Self {
        Self {
            allocator: EventIdAllocator::new(token),
            events: Vec::new(),
        }
    }

    /// Returns the number of recorded events.
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Returns whether the event log is empty.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Returns the chronological event history.
    pub fn events(&self) -> &[EventEnvelope] {
        &self.events
    }

    /// Determines the next chronological event stamp
    /// without modifying the log.
    fn next_stamp(
        &self,
        tick: SimulationTick,
    ) -> Result<EventStamp, EventRecordError> {
        let Some(last) = self.events.last() else {
            return Ok(EventStamp::new(tick, 0));
        };

        let previous = last.metadata().stamp();

        if tick < previous.tick() {
            return Err(
                EventRecordError::TickRegression {
                    previous: previous.tick(),
                    attempted: tick,
                }
            );
        }

        let sequence = if tick == previous.tick() {
            previous
                .sequence()
                .checked_add(1)
                .ok_or(EventRecordError::SequenceExhausted)?
        } else {
            0
        };

        Ok(EventStamp::new(tick, sequence))
    }

    /// Records a domain event without causal references.
    pub fn record(
        &mut self,
        tick: SimulationTick,
        event: DomainEvent,
    ) -> Result<EventId, EventRecordFailure> {
        self.record_with_causes(tick, event, [])
    }

    /// Records an event with its associated causal references.
    ///
    /// Referenced parent events must already exist in this log.
    /// Action attempt references are preserved for validation
    /// by the future simulation infrastructure.
    pub fn record_with_causes(
        &mut self,
        tick: SimulationTick,
        event: DomainEvent,
        causes: impl IntoIterator<Item = EventCause>,
    ) -> Result<EventId, EventRecordFailure> {
        let causes: BTreeSet<EventCause> =
            causes.into_iter().collect();

        let stamp = match self.next_stamp(tick) {
            Ok(stamp) => stamp,
            Err(error) => {
                return Err(EventRecordFailure {
                    tick,
                    event,
                    causes,
                    error,
                });
            }
        };

        let unknown_parent = causes
            .iter()
            .find_map(|cause| {
                match *cause {
                    EventCause::Event(id)
                        if !self.contains(id) =>
                    {
                        Some(id)
                    }
                    _ => None,
                }
            });

        if let Some(parent) = unknown_parent {
            return Err(EventRecordFailure {
                tick,
                event,
                causes,
                error: EventRecordError::UnknownParentEvent {
                    parent,
                },
            });
        }

        let Some(id) = self.allocator.allocate() else {
            return Err(EventRecordFailure {
                tick,
                event,
                causes,
                error: EventRecordError::IdentityExhausted,
            });
        };

        let metadata = EventMetadata::with_causes(
            id,
            stamp,
            causes,
        );

        let envelope = EventEnvelope::new(
            metadata,
            event,
        );

        self.events.push(envelope);

        Ok(id)
    }

}

//-----------------------------------------------------
// EventLog accessors
//-----------------------------------------------------

impl EventLog {
    
    /// Returns the recorded event with the supplied identity.
    ///
    /// Returns None if the identity belongs to another
    /// namespace or does not identify a recorded event.
    pub fn get(&self, id: EventId) -> Option<&EventEnvelope> {
        if id.namespace() != self.allocator.namespace() {
            return None;
        }

        let index = usize::try_from(id.value()).ok()?;

        self.events
            .get(index)
            .filter(|envelope| envelope.metadata().id() == id)
    }

    /// Returns whether the supplied event identity exists
    /// in this log.
    pub fn contains(&self, id: EventId) -> bool {
        self.get(id).is_some()
    }

}