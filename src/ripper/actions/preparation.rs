//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::Registry;
use crate::ripper::core::position::Offset;
use crate::ripper::world::ids::EntityId;

use super::{
    ActionCode,
    ActionIntent,
    ActionRequest,
    DefinedAction,
    DefinedActionError,
    ResolvedAction,
};

//-----------------------------------------------------
// NativeAction
//-----------------------------------------------------

/// A prepared operation implemented directly by the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NativeAction {
    Wait,

    Move {
        offset: Offset,
    },
}

//-----------------------------------------------------
// PreparedOperation
//-----------------------------------------------------

/// An operation whose runtime parameters have been validated.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PreparedOperation {
    Native(NativeAction),
    Defined(DefinedAction),
}

//-----------------------------------------------------
// PreparedAction
//-----------------------------------------------------

/// A structurally valid action awaiting simulation evaluation.
///
/// Preparation does not guarantee authorization,
/// capability or successful execution.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PreparedAction {
    actor: EntityId,
    code: ActionCode,
    operation: PreparedOperation,
}

//-----------------------------------------------------
// PreparedAction impl
//-----------------------------------------------------

impl PreparedAction {
    /// Returns the requesting actor.
    pub const fn actor(&self) -> EntityId {
        self.actor
    }

    /// Returns the original submitted action code.
    pub const fn code(&self) -> ActionCode {
        self.code
    }

    /// Returns the prepared operation.
    pub fn operation(&self) -> &PreparedOperation {
        &self.operation
    }
}

//-----------------------------------------------------
// ActionPreparationError
//-----------------------------------------------------

/// Describes why a resolved action could not be prepared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionPreparationError {
    UnexpectedNativeParameters,
    DefinedAction(DefinedActionError),
}

//-----------------------------------------------------
// ActionPreparationFailure
//-----------------------------------------------------

/// Preserves a rejected request, its resolved intention,
/// and the reason preparation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionPreparationFailure {
    pub request: ActionRequest,
    pub intent: ActionIntent,
    pub error: ActionPreparationError,
}

//-----------------------------------------------------
// Prepare Action
//-----------------------------------------------------

/// Validates a resolved action and prepares its operation.
///
/// This function does not access or modify world state.
pub fn prepare_action(
    registry: &Registry,
    resolved: ResolvedAction,
) -> Result<PreparedAction, ActionPreparationFailure> {
    let (request, intent) = resolved.into_parts();

    let (actor, code, parameters) = request.into_parts();

    let operation = match intent {
        ActionIntent::Wait
        | ActionIntent::Move { .. }
            if !parameters.is_empty() =>
        {
            return Err(ActionPreparationFailure {
                request: ActionRequest::with_parameters(
                    actor,
                    code,
                    parameters,
                ),

                intent,

                error:
                    ActionPreparationError::UnexpectedNativeParameters,
            });
        }

        ActionIntent::Wait => {
            PreparedOperation::Native(NativeAction::Wait)
        }

        ActionIntent::Move { offset } => {
            PreparedOperation::Native(
                NativeAction::Move { offset }
            )
        }

        ActionIntent::Invoke { def_id } => {
            match DefinedAction::new_recoverable(
                registry,
                def_id,
                parameters,
            ) {
                Ok(action) => {
                    PreparedOperation::Defined(action)
                }

                Err(failure) => {
                    return Err(ActionPreparationFailure {
                        request: ActionRequest::with_parameters(
                            actor,
                            code,
                            failure.parameters,
                        ),

                        intent,

                        error: ActionPreparationError::DefinedAction(
                            failure.error
                        ),
                    });
                }
            }
        }
    };

    Ok(PreparedAction {
        actor,
        code,
        operation,
    })
}