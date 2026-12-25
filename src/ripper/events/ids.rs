//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::runtime_id::{
    RuntimeId,
    IdAllocator,
};

use super::DomainEvent;

//-----------------------------------------------------
// EventId
//-----------------------------------------------------

/// Strongly typed runtime identity of an individual
/// domain event occurrence.
pub type EventId = RuntimeId<DomainEvent>;

//-----------------------------------------------------
// EventIdAllocator
//-----------------------------------------------------

/// Allocates unique event identities within its
/// assigned namespace.
pub type EventIdAllocator = IdAllocator<DomainEvent>;