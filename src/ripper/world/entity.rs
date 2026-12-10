//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;

//-----------------------------------------------------
// Entity
//-----------------------------------------------------

/// Represents the runtime state of an entity.
///
/// Runtime identity is managed externally by the
/// storage infrastructure.
#[derive(Debug)]
pub struct Entity {
    def_id: EntityDefId,
    position: Position,
}

//-----------------------------------------------------
// Entity impl
//-----------------------------------------------------

impl Entity {
    pub const fn new(
        def_id: EntityDefId,
        position: Position,
    ) -> Self {
        Self {
            def_id,
            position,
        }
    }

    pub const fn def_id(&self) -> EntityDefId {
        self.def_id
    }

    pub const fn position(&self) -> Position {
        self.position
    }
}