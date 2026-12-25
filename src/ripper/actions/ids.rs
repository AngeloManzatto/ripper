//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::runtime_id::{
    RuntimeId,
    IdAllocator,
};

use super::ActionRequest;

//-----------------------------------------------------
// ActionAttemptId
//-----------------------------------------------------

/// Strongly typed runtime identity of an individual
/// attempt to perform an action.
///
/// Independent of the action's code, definition,
/// parameters and eventual outcome.
pub type ActionAttemptId = RuntimeId<ActionRequest>;

//-----------------------------------------------------
// ActionAttemptIdAllocator
//-----------------------------------------------------

/// Allocates unique action attempt identities within
/// its assigned namespace.
pub type ActionAttemptIdAllocator = IdAllocator<ActionRequest>;