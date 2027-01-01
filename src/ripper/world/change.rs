//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::ids::EntityId;
use super::components::location::Location;

//-----------------------------------------------------
// RelocationChange
//-----------------------------------------------------

/// Represents a proposed relocation of an entity.
///
/// Describes a state modification without applying it
/// or determining whether gameplay rules permit it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RelocationChange {
    entity_id: EntityId,
    origin: Location,
    destination: Location,
}

//-----------------------------------------------------
// RelocationChange impl
//-----------------------------------------------------

impl RelocationChange {
    /// Creates a relocation change.
    ///
    /// Returns None when the origin and destination
    /// are identical.
    pub fn new(
        entity_id: EntityId,
        origin: Location,
        destination: Location,
    ) -> Option<Self> {
        if origin == destination {
            return None;
        }

        Some(Self {
            entity_id,
            origin,
            destination,
        })
    }

    /// Returns the entity being relocated.
    pub const fn entity_id(&self) -> EntityId {
        self.entity_id
    }

    /// Returns the expected origin of the entity.
    pub const fn origin(&self) -> Location {
        self.origin
    }

    /// Returns the proposed destination.
    pub const fn destination(&self) -> Location {
        self.destination
    }
}

//-----------------------------------------------------
// WorldChange
//-----------------------------------------------------

/// Represents a primitive modification proposed
/// for the authoritative world state.
///
/// Does not represent an already committed change.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WorldChange {
    RelocateEntity(RelocationChange),
}

//-----------------------------------------------------
// WorldChangeTarget
//-----------------------------------------------------

/// Identifies an exclusive world-state write target.
///
/// Different changes may affect the same entity
/// without addressing the same state target.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
)]
pub enum WorldChangeTarget {
    EntityLocation(EntityId),
}

//-----------------------------------------------------
// WorldChange impl
//-----------------------------------------------------

impl WorldChange {
    /// Returns the exclusive write targets associated
    /// with this primitive world change.
    ///
    /// Does not validate the change or determine
    /// how competing writes should be resolved.
    pub fn exclusive_write_targets(
        &self,
    ) -> impl Iterator<Item = WorldChangeTarget> {
        let target = match self {
            Self::RelocateEntity(change) => {
                WorldChangeTarget::EntityLocation(
                    change.entity_id(),
                )
            }
        };

        std::iter::once(target)
    }
}