//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::world::ids::EntityId;

use super::ActionCode;

//-----------------------------------------------------
// ActionRequest
//-----------------------------------------------------

/// Represents an entity's request to perform an action
/// identified by a numerical action code.
///
/// Independent of the controller that generated it.
///
/// Does not resolve the action's meaning, validate
/// the actor's existence or authorize its execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActionRequest {
    actor: EntityId,
    code: ActionCode,
}

//-----------------------------------------------------
// ActionRequest impl
//-----------------------------------------------------

impl ActionRequest {
    /// Creates an action request associated with
    /// the supplied runtime entity.
    pub const fn new(
        actor: EntityId,
        code: ActionCode,
    ) -> Self {
        Self { actor, code }
    }

    /// Returns the runtime identity of the actor.
    pub const fn actor(self) -> EntityId {
        self.actor
    }

    /// Returns the requested numerical action code.
    pub const fn code(self) -> ActionCode {
        self.code
    }
}