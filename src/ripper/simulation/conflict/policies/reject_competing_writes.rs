//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeSet;
use std::convert::Infallible;

use crate::ripper::actions::ActionRejection;

use crate::ripper::core::time::SimulationTick;

use crate::ripper::world::world::World;

use super::super::{
    ChangeProposal,
    ConflictPolicy,
    ProposalRejection,
    competing_writes,
};

//-----------------------------------------------------
// RejectCompetingWrites
//-----------------------------------------------------

/// Neutral conflict policy that rejects every
/// proposal participating in competing exclusive
/// world-state writes.
///
/// Does not establish priority between proposals.
/// Rejection information is supplied externally.
#[derive(Debug, Clone)]
pub struct RejectCompetingWrites {
    rejection: ActionRejection,
}

//-----------------------------------------------------
// RejectCompetingWrites impl
//-----------------------------------------------------

impl RejectCompetingWrites {
    /// Creates a neutral competing-write policy
    /// using the supplied rejection information.
    pub fn new(rejection: ActionRejection) -> Self {
        Self { rejection }
    }
}

//-----------------------------------------------------
// ConflictPolicy impl
//-----------------------------------------------------

impl ConflictPolicy for RejectCompetingWrites {
    type Error = Infallible;

    fn evaluate(
        &self,
        _world: &World,
        _target_tick: SimulationTick,
        proposals: &[ChangeProposal],
    ) -> Result<Vec<ProposalRejection>, Self::Error> {
        let rejected_keys: BTreeSet<_> =
            competing_writes(proposals)
                .into_iter()
                .flat_map(|competition| {
                    competition.claims
                })
                .map(|claim| claim.proposal)
                .collect();

        let rejections = rejected_keys
            .into_iter()
            .map(|key| {
                ProposalRejection::new(
                    key,
                    self.rejection.clone(),
                )
            })
            .collect();

        Ok(rejections)
    }
}