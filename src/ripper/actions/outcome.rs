//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::payload::Payload;
use super::preparation::PreparedAction;

//-----------------------------------------------------
// ActionRejection
//-----------------------------------------------------

/// Information produced by a simulation rule when
/// rejecting a prepared action.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ActionRejection {
    source_rule: String,
    reason_code: String,
    evidence: Payload,
}

//-----------------------------------------------------
// ActionRejection impl
//-----------------------------------------------------

impl ActionRejection {
    /// Creates rejection information produced by a rule.
    pub fn new(
        source_rule: impl Into<String>,
        reason_code: impl Into<String>,
        evidence: Payload,
    ) -> Self {
        Self {
            source_rule: source_rule.into(),
            reason_code: reason_code.into(),
            evidence,
        }
    }

    /// Returns the name of the rule responsible
    /// for rejecting the action.
    pub fn source_rule(&self) -> &str {
        &self.source_rule
    }

    /// Returns the symbolic reason for the rejection.
    pub fn reason_code(&self) -> &str {
        &self.reason_code
    }

    /// Returns the evidence supporting the rejection.
    pub fn evidence(&self) -> &Payload {
        &self.evidence
    }
}

//-----------------------------------------------------
// ActionOutcomeStatus
//-----------------------------------------------------

/// Represents the result of evaluating a prepared action
/// under the simulation's rules.
//-----------------------------------------------------
// ActionOutcomeStatus
//-----------------------------------------------------

/// Represents the result of evaluating a prepared action
/// under the simulation's rules.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ActionOutcomeStatus {
    Completed,
    Rejected(ActionRejection),
}

//-----------------------------------------------------
// ActionOutcome
//-----------------------------------------------------

/// Records the outcome of a prepared action.
///
/// Preserves the original prepared operation and the
/// result of its evaluation by the simulation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ActionOutcome {
    action: PreparedAction,
    status: ActionOutcomeStatus,
}

//-----------------------------------------------------
// ActionOutcome impl
//-----------------------------------------------------

impl ActionOutcome {
    /// Creates an outcome for a prepared action.
    pub fn new(
        action: PreparedAction,
        status: ActionOutcomeStatus,
    ) -> Self {
        Self { action, status }
    }

    /// Returns the original prepared action.
    pub fn action(&self) -> &PreparedAction {
        &self.action
    }

    /// Returns the outcome status.
    pub const fn status(&self) -> &ActionOutcomeStatus {
        &self.status
    }

    /// Consumes the outcome and returns its owned parts.
    pub fn into_parts(self) -> (
        PreparedAction,
        ActionOutcomeStatus,
    ) {
        (self.action, self.status)
    }
}