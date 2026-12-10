//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::runtime_id::{
    RuntimeId,
    IdAllocator,
};

use crate::ripper::world::entity::Entity;

//-----------------------------------------------------
// EntityId
//-----------------------------------------------------

/// Identifies an individual runtime entity.
pub type EntityId = RuntimeId<Entity>;

//-----------------------------------------------------
// EntityIdAllocator
//-----------------------------------------------------

/// Allocates sequential runtime entity identities.
pub type EntityIdAllocator = IdAllocator<Entity>;