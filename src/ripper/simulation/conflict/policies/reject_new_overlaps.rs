//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeSet;

use crate::ripper::actions::ActionRejection;
use crate::ripper::core::time::SimulationTick;

use crate::ripper::world::change::WorldChange;
use crate::ripper::world::world::World;

use crate::ripper::world::spatial::occupancy::{
    ProjectedOccupancy,
    ProjectedOccupancyError,
};

use super::super::{
    ChangeProposal,
    ConflictPolicy,
    ProposalRejection,
};

//-----------------------------------------------------
// RejectNewOverlaps
//-----------------------------------------------------

/// Neutral spatial policy that rejects proposal
/// groups introducing new solid occupancy overlaps.
///
/// Existing overlaps are not rejected merely
/// because they remain present in the projection.
#[derive(Debug, Clone)]
pub struct RejectNewOverlaps {
    rejection: ActionRejection,
}

//-----------------------------------------------------
// RejectNewOverlaps impl
//-----------------------------------------------------

impl RejectNewOverlaps {
    /// Creates the policy using externally supplied
    /// rejection information.
    pub fn new(rejection: ActionRejection) -> Self {
        Self { rejection }
    }
}

//-----------------------------------------------------
// ConflictPolicy impl
//-----------------------------------------------------

impl ConflictPolicy for RejectNewOverlaps {
    type Error = ProjectedOccupancyError;

    fn evaluate(
        &self,
        world: &World,
        _target_tick: SimulationTick,
        proposals: &[ChangeProposal],
    ) -> Result<Vec<ProposalRejection>, Self::Error> {
        let relocations = proposals
            .iter()
            .flat_map(|proposal| proposal.changes())
            .map(|change| {
                match change {
                    WorldChange::RelocateEntity(relocation) => {
                        *relocation
                    }
                }
            });

        let occupancy = ProjectedOccupancy::from_relocations(
            world,
            relocations,
        )?;

        let rejected_entities: BTreeSet<_> = occupancy
            .assess_modified_overlaps()
            .into_iter()
            .flat_map(|overlap| overlap.entering_occupants)
            .collect();

        let rejections = proposals
            .iter()
            .filter(|proposal| {
                proposal.changes().iter().any(|change| {
                    match change {
                        WorldChange::RelocateEntity(relocation) => {
                            rejected_entities.contains(
                                &relocation.entity_id(),
                            )
                        }
                    }
                })
            })
            .map(|proposal| {
                ProposalRejection::new(
                    proposal.key().clone(),
                    self.rejection.clone(),
                )
            })
            .collect();

        Ok(rejections)
    }
}