//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::ActionAttemptId;

use crate::ripper::simulation::schedule::SystemKey;

use crate::ripper::world::change::WorldChange;

//-----------------------------------------------------
// ProposalKey
//-----------------------------------------------------

/// Identifies a proposal group within a simulation step.
///
/// Action proposals are identified by their attempt IDs.
/// Systems may produce independently identified groups.
///
/// Does not represent execution priority.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
)]
pub enum ProposalKey {
    ActionAttempt(ActionAttemptId),

    System {
        system: SystemKey,
        group: u32,
    },
}

//-----------------------------------------------------
// ChangeProposal
//-----------------------------------------------------

/// Associates a proposal identity with a group of
/// candidate world changes.
///
/// The changes are intended to be evaluated together
/// during conflict resolution.
///
/// Does not authorize or commit any world changes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ChangeProposal {
    key: ProposalKey,
    changes: Vec<WorldChange>,
}

//-----------------------------------------------------
// ChangeProposal impl
//-----------------------------------------------------

impl ChangeProposal {
    /// Creates a group of proposed world changes.
    pub fn new(
        key: ProposalKey,
        changes: Vec<WorldChange>,
    ) -> Self {
        Self {
            key,
            changes,
        }
    }

    /// Returns the proposal identity.
    pub const fn key(&self) -> &ProposalKey {
        &self.key
    }

    /// Returns the candidate world changes.
    pub fn changes(&self) -> &[WorldChange] {
        &self.changes
    }

    /// Consumes the proposal and returns its parts.
    pub fn into_parts(self) -> (
        ProposalKey,
        Vec<WorldChange>,
    ) {
        (self.key, self.changes)
    }
}