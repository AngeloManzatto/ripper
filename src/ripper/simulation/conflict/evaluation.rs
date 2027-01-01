//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeSet;

use crate::ripper::core::time::SimulationTick;

use crate::ripper::world::world::World;

use super::{
    ChangeProposal,
    ConflictPolicy,
    ProposalKey,
    ProposalRejection,
};

//-----------------------------------------------------
// ConflictEvaluationError
//-----------------------------------------------------

/// Describes a structural or policy evaluation
/// failure during conflict assessment.
///
/// Ordinary proposal rejections are not errors.
#[derive(Debug, PartialEq, Eq)]
pub enum ConflictEvaluationError<E> {
    DuplicateProposalKey(ProposalKey),

    UnknownRejectedProposal(ProposalKey),

    DuplicateRejection(ProposalKey),

    Policy(E),
}

//-----------------------------------------------------
// PolicyResolution
//-----------------------------------------------------

/// Contains the remaining candidate proposals
/// and accumulated rejections after evaluating
/// a conflict policy until no further rejections
/// are produced.
///
/// Does not represent committed world changes.
#[derive(Debug)]
pub struct PolicyResolution {
    remaining: Vec<ChangeProposal>,
    rejected: Vec<ProposalRejection>,
}

//-----------------------------------------------------
// PolicyResolution impl
//-----------------------------------------------------

impl PolicyResolution {
    /// Returns proposals surviving this policy.
    pub fn remaining(&self) -> &[ChangeProposal] {
        &self.remaining
    }

    /// Returns accumulated proposal rejections.
    pub fn rejected(&self) -> &[ProposalRejection] {
        &self.rejected
    }

    /// Consumes the resolution and returns its parts.
    pub fn into_parts(self) -> (
        Vec<ChangeProposal>,
        Vec<ProposalRejection>,
    ) {
        (self.remaining, self.rejected)
    }
}

//-----------------------------------------------------
// evaluate_conflict_policy
//-----------------------------------------------------

/// Evaluates a conflict policy against candidate
/// proposal groups.
///
/// Validates candidate identities and returned
/// rejection decisions.
///
/// Rejections are returned in deterministic
/// proposal identity order.
///
/// Does not commit world changes.
pub fn evaluate_conflict_policy<P>(
    world: &World,
    target_tick: SimulationTick,
    proposals: &[ChangeProposal],
    policy: &P,
) -> Result<
    Vec<ProposalRejection>,
    ConflictEvaluationError<P::Error>,
>
where
    P: ConflictPolicy + ?Sized,
{
    let mut candidate_keys = BTreeSet::new();

    for proposal in proposals {
        if !candidate_keys.insert(proposal.key()) {
            return Err(
                ConflictEvaluationError::DuplicateProposalKey(
                    proposal.key().clone(),
                ),
            );
        }
    }

    let mut rejections = policy
        .evaluate(world, target_tick, proposals)
        .map_err(ConflictEvaluationError::Policy)?;

    rejections.sort_unstable_by(|a, b| {
        a.key().cmp(b.key())
    });

    for rejection in &rejections {
        if !candidate_keys.contains(&rejection.key()) {
            return Err(
                ConflictEvaluationError::UnknownRejectedProposal(
                    rejection.key().clone(),
                ),
            );
        }
    }

    for pair in rejections.windows(2) {
        if pair[0].key() == pair[1].key() {
            return Err(
                ConflictEvaluationError::DuplicateRejection(
                    pair[0].key().clone(),
                ),
            );
        }
    }

    Ok(rejections)
}

//-----------------------------------------------------
// resolve_conflict_policy
//-----------------------------------------------------

/// Repeatedly evaluates a conflict policy and
/// removes rejected proposal groups.
///
/// Rejected proposals are not reconsidered during
/// this resolution process.
///
/// Terminates when no further rejections occur.
///
/// Does not modify the authoritative world.
pub fn resolve_conflict_policy<P>(
    world: &World,
    target_tick: SimulationTick,
    mut proposals: Vec<ChangeProposal>,
    policy: &P,
) -> Result<
    PolicyResolution,
    ConflictEvaluationError<P::Error>,
>
where
    P: ConflictPolicy + ?Sized,
{
    let mut rejected = Vec::new();

    proposals.sort_unstable_by(|a, b| {
        a.key().cmp(b.key())
    });

    loop {
        let decisions = evaluate_conflict_policy(
            world,
            target_tick,
            &proposals,
            policy,
        )?;

        if decisions.is_empty() {
            break;
        }

        {
            let rejected_keys: BTreeSet<_> = decisions
                .iter()
                .map(|decision| decision.key())
                .collect();

            proposals.retain(|proposal| {
                !rejected_keys.contains(&proposal.key())
            });
        }

        rejected.extend(decisions);
    }

    rejected.sort_unstable_by(|a, b| {
        a.key().cmp(b.key())
    });

    Ok(PolicyResolution {
        remaining: proposals,
        rejected,
    })
}