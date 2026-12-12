//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::runtime_id::{
    RuntimeId,
    IdAllocator,
};

use crate::ripper::world::entity::Entity;
use crate::ripper::world::level::Level;

//-----------------------------------------------------
// EntityId
//-----------------------------------------------------

/// Identifies an individual runtime entity.
pub type EntityId = RuntimeId<Entity>;

//-----------------------------------------------------
// LevelId
//-----------------------------------------------------

/// Strongly typed identity of a runtime level.
pub type LevelId = RuntimeId<Level>;

//-----------------------------------------------------
// EntityIdAllocator
//-----------------------------------------------------

/// Allocates sequential runtime entity identities.
pub type EntityIdAllocator = IdAllocator<Entity>;