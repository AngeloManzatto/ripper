//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::ActionRejection;

use crate::ripper::core::time::SimulationTick;

use crate::ripper::world::world::World;

use super::{
    ChangeProposal,
    ProposalKey,
};

//-----------------------------------------------------
// ProposalRejection
//-----------------------------------------------------

/// Associates a rejected proposal group with the
/// symbolic reason produced by a simulation rule.
///
/// Rejecting a proposal rejects its entire group
/// of candidate world changes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProposalRejection {
    key: ProposalKey,
    rejection: ActionRejection,
}

//-----------------------------------------------------
// ProposalRejection impl
//-----------------------------------------------------

impl ProposalRejection {
    /// Creates rejection information for a proposal.
    pub fn new(
        key: ProposalKey,
        rejection: ActionRejection,
    ) -> Self {
        Self {
            key,
            rejection,
        }
    }

    /// Returns the rejected proposal identity.
    pub const fn key(&self) -> &ProposalKey {
        &self.key
    }

    /// Returns the rule-generated rejection information.
    pub const fn rejection(&self) -> &ActionRejection {
        &self.rejection
    }

    /// Consumes the rejection and returns its parts.
    pub fn into_parts(self) -> (
        ProposalKey,
        ActionRejection,
    ) {
        (self.key, self.rejection)
    }
}

//-----------------------------------------------------
// ConflictPolicy
//-----------------------------------------------------

/// Defines how a simulation evaluates conflicts
/// among candidate proposal groups.
///
/// Policies inspect the same authoritative world
/// state and receive the complete active candidate
/// collection.
///
/// Does not authorize or commit world changes.
pub trait ConflictPolicy {
    type Error;

    /// Returns proposal groups rejected during
    /// this policy evaluation.
    ///
    /// Each rejected key must identify an active
    /// candidate proposal and appear only once.
    ///
    /// An empty collection indicates that no
    /// proposals were rejected by this evaluation.
    ///
    /// Evaluation failures are distinct from
    /// ordinary rule-generated rejections.
    fn evaluate(
        &self,
        world: &World,
        target_tick: SimulationTick,
        proposals: &[ChangeProposal],
    ) -> Result<Vec<ProposalRejection>, Self::Error>;
}