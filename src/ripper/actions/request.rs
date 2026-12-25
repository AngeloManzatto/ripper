//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::world::ids::EntityId;
use crate::ripper::payload::Payload;

use super::code::ActionCode;

//-----------------------------------------------------
// ActionRequest
//-----------------------------------------------------

/// An action submitted by an actor.
///
/// Contains an external action code and optional runtime
/// parameters, without implying authorization or execution.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ActionRequest {
    actor: EntityId,
    code: ActionCode,
    parameters: Payload,
}

//-----------------------------------------------------
// ActionRequest impl
//-----------------------------------------------------

impl ActionRequest {
    /// Creates an action request without parameters.
    pub fn new(
        actor: EntityId,
        code: ActionCode,
    ) -> Self {
        Self::with_parameters(
            actor,
            code,
            Payload::default(),
        )
    }

    /// Creates an action request with runtime parameters.
    pub fn with_parameters(
        actor: EntityId,
        code: ActionCode,
        parameters: Payload,
    ) -> Self {
        Self {
            actor,
            code,
            parameters,
        }
    }

    /// Returns the requesting actor.
    pub const fn actor(&self) -> EntityId {
        self.actor
    }

    /// Returns the submitted action code.
    pub const fn code(&self) -> ActionCode {
        self.code
    }

    /// Returns the submitted runtime parameters.
    pub fn parameters(&self) -> &Payload {
        &self.parameters
    }

    /// Consumes the request and returns its individual parts.
    pub fn into_parts(self) -> (EntityId, ActionCode, Payload) {
        (self.actor, self.code, self.parameters)
    }
}