//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::defined::DefinedEvent;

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
// NativeEvent
//-----------------------------------------------------

/// A domain event whose representation is defined
/// directly by the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NativeEvent {
    EntityRelocated(EntityRelocated),
}

//-----------------------------------------------------
// DomainEvent
//-----------------------------------------------------

/// A fact recorded by the simulation.
///
/// Events may be represented by native engine types
/// or by externally defined content schemas.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DomainEvent {
    Native(NativeEvent),
    Defined(DefinedEvent),
}

//-----------------------------------------------------
// DomainEvent conversions
//-----------------------------------------------------

impl From<EntityRelocated> for DomainEvent {
    fn from(event: EntityRelocated) -> Self {
        Self::Native(
            NativeEvent::EntityRelocated(event)
        )
    }
}

impl From<NativeEvent> for DomainEvent {
    fn from(event: NativeEvent) -> Self {
        Self::Native(event)
    }
}

impl From<DefinedEvent> for DomainEvent {
    fn from(event: DefinedEvent) -> Self {
        Self::Defined(event)
    }
}