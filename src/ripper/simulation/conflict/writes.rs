//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeMap;

use crate::ripper::world::change::WorldChangeTarget;

use super::{
    ChangeProposal,
    ProposalKey,
};

//-----------------------------------------------------
// WriteClaim
//-----------------------------------------------------

/// Identifies the proposal and primitive change
/// claiming an exclusive world-state target.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct WriteClaim {
    pub proposal: ProposalKey,
    pub change_index: usize,
}

//-----------------------------------------------------
// CompetingWrite
//-----------------------------------------------------

/// Describes multiple primitive changes claiming
/// the same exclusive world-state target.
///
/// Represents competing claims without determining
/// which proposals should be accepted or rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompetingWrite {
    pub target: WorldChangeTarget,
    pub claims: Vec<WriteClaim>,
}

//-----------------------------------------------------
// competing_writes
//-----------------------------------------------------

/// Discovers competing exclusive write claims.
///
/// Preserves proposal provenance and primitive
/// change indices.
///
/// Results are ordered by target and claims are
/// ordered by proposal identity and change index.
///
/// Assumes proposal identities have already been
/// validated.
///
/// Does not evaluate policies or modify world state.
pub fn competing_writes(
    proposals: &[ChangeProposal],
) -> Vec<CompetingWrite> {
    let mut targets: BTreeMap<
        WorldChangeTarget,
        Vec<WriteClaim>,
    > = BTreeMap::new();

    for proposal in proposals {
        for (change_index, change) in
            proposal.changes().iter().enumerate()
        {
            for target in change.exclusive_write_targets() {
                targets
                    .entry(target)
                    .or_default()
                    .push(WriteClaim {
                        proposal: proposal.key().clone(),
                        change_index,
                    });
            }
        }
    }

    targets
        .into_iter()
        .filter_map(|(target, mut claims)| {
            if claims.len() < 2 {
                return None;
            }

            claims.sort_unstable();

            Some(CompetingWrite {
                target,
                claims,
            })
        })
        .collect()
}