//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;

//-----------------------------------------------------
// Entity
//-----------------------------------------------------

/// Minimal runtime entity record associated with
/// a content definition.
///
/// Runtime capabilities and spatial state are managed
/// independently through components.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entity {
    def_id: EntityDefId,
}

//-----------------------------------------------------
// Entity impl
//-----------------------------------------------------

impl Entity {
    pub const fn new(def_id: EntityDefId) -> Self {
        Self { def_id }
    }

    pub const fn def_id(&self) -> EntityDefId {
        self.def_id
    }
}
