//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::{
    ActionRejection,
    PreparedAction,
};

use crate::ripper::world::change::WorldChange;

//-----------------------------------------------------
// ActionPlanDecision
//-----------------------------------------------------

/// Represents the result of planning a prepared action.
///
/// Proposed changes have not yet been committed to
/// the world and may require further evaluation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ActionPlanDecision {
    Proposed(Vec<WorldChange>),
    Rejected(ActionRejection),
}

//-----------------------------------------------------
// ActionPlan
//-----------------------------------------------------

/// Associates a prepared action with its proposed
/// world changes or a rule-generated rejection.
///
/// An action plan does not modify the world or
/// represent a finalized action outcome.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ActionPlan {
    action: PreparedAction,
    decision: ActionPlanDecision,
}

//-----------------------------------------------------
// ActionPlan impl
//-----------------------------------------------------

impl ActionPlan {
    /// Creates a new action plan.
    pub fn new(
        action: PreparedAction,
        decision: ActionPlanDecision,
    ) -> Self {
        Self {
            action,
            decision,
        }
    }

    /// Returns the prepared action being planned.
    pub const fn action(&self) -> &PreparedAction {
        &self.action
    }

    /// Returns the planning decision.
    pub const fn decision(&self) -> &ActionPlanDecision {
        &self.decision
    }

    /// Consumes the plan and returns its constituent parts.
    pub fn into_parts(self) -> (
        PreparedAction,
        ActionPlanDecision,
    ) {
        (self.action, self.decision)
    }
}