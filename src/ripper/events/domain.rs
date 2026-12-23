//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::EntityId;

//-----------------------------------------------------
// EntityRelocated
//-----------------------------------------------------

/// Describes a committed change in an entity's location.
///
/// Preserves the runtime identity, origin and destination
/// of the relocated entity.
///
/// Origin and destination must be different.
///
/// The event does not execute or independently verify
/// the relocation. Its producer is responsible for
/// recording a successfully committed state change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityRelocated {
    entity_id: EntityId,
    origin: Location,
    destination: Location,
}

//-----------------------------------------------------
// EntityRelocated impl
//-----------------------------------------------------

impl EntityRelocated {
    /// Creates a relocation event if the entity's
    /// location has changed.
    ///
    /// Returns None when origin and destination
    /// are identical.
    pub fn new(entity_id: EntityId, origin: Location, destination: Location) -> Option<Self> {
        if origin == destination {
            return None;
        }

        Some(Self {
            entity_id,
            origin,
            destination,
        })
    }

    /// Returns the relocated entity's runtime identity.
    pub const fn entity_id(self) -> EntityId {
        self.entity_id
    }

    /// Returns the entity's previous location.
    pub const fn origin(self) -> Location {
        self.origin
    }

    /// Returns the entity's resulting location.
    pub const fn destination(self) -> Location {
        self.destination
    }
}

//-----------------------------------------------------
// DomainEvent
//-----------------------------------------------------

/// Represents a recorded change in the simulated world.
///
/// Domain events describe facts rather than requests
/// or instructions to modify world state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DomainEvent {
    /// An entity changed its authoritative location.
    EntityRelocated(EntityRelocated),
}
