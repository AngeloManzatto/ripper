//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::ActionRejection;

use crate::ripper::world::world::World;

use crate::ripper::world::spatial::movement::{
    MovementAssessment,
    MovementAssessmentError,
};

use crate::ripper::core::position::Offset;
use crate::ripper::world::ids::EntityId;

//-----------------------------------------------------
// MovementPolicyDecision
//-----------------------------------------------------

/// Represents the decision of a movement policy.
///
/// Permission does not guarantee that the movement
/// will survive subsequent rules or conflict resolution.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MovementPolicyDecision {
    Permit,

    Reject(ActionRejection),
}

//-----------------------------------------------------
// MovementPolicy
//-----------------------------------------------------

/// Defines how a simulation evaluates proposed movement
/// using world state and spatial assessments.
pub trait MovementPolicy {
    /// Evaluates a successfully assessed movement.
    fn evaluate(
        &self,
        world: &World,
        assessment: &MovementAssessment,
    ) -> MovementPolicyDecision;

    /// Optionally interprets an assessment failure
    /// as a gameplay rejection.
    ///
    /// Returning None preserves the original failure.
    fn reject_assessment_failure(
        &self,
        _world: &World,
        _actor: EntityId,
        _offset: Offset,
        _error: &MovementAssessmentError,
    ) -> Option<ActionRejection> {
        None
    }
}