//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::{
    ActionAttempt,
    ActionRejection,
    PreparedAction,
};

use crate::ripper::core::time::SimulationTick;

use crate::ripper::simulation::plan::ActionPlanDecision;

use crate::ripper::simulation::planning::{
    AttemptPlanningError,
    PlanningBatch,
};

use crate::ripper::simulation::systems::SystemProposalBatch;

use super::{
    ChangeProposal,
    ProposalKey,
};

//-----------------------------------------------------
// ActionProposal
//-----------------------------------------------------

/// Preserves the prepared action and its planning status
/// after candidate world changes have been extracted.
///
/// Proposed actions correspond to candidate groups
/// identified by their action attempt IDs.
#[derive(Debug)]
pub enum ActionProposal {
    Proposed(PreparedAction),

    Rejected {
        action: PreparedAction,
        rejection: ActionRejection,
    },
}

//-----------------------------------------------------
// ActionProposalResult
//-----------------------------------------------------

/// Preserves the action attempt identity and any
/// earlier pipeline failure.
pub type ActionProposalResult<E> = Result<
    ActionAttempt<ActionProposal>,
    ActionAttempt<AttemptPlanningError<E>>,
>;

//-----------------------------------------------------
// ProposalBatchTickMismatch
//-----------------------------------------------------

/// Indicates that proposal batches belong to different
/// target simulation ticks.
///
/// Preserves ownership of both original batches.
#[derive(Debug)]
pub struct ProposalBatchTickMismatch<E> {
    pub planning: PlanningBatch<E>,
    pub systems: SystemProposalBatch,
}

//-----------------------------------------------------
// ProposalBatch
//-----------------------------------------------------

/// Contains candidate change groups originating from
/// action attempts and simulation systems.
///
/// Does not resolve conflicts or commit changes.
#[derive(Debug)]
pub struct ProposalBatch<E> {
    target_tick: SimulationTick,
    attempts: Vec<ActionProposalResult<E>>,
    proposals: Vec<ChangeProposal>,
}

//-----------------------------------------------------
// ProposalBatch impl
//-----------------------------------------------------

impl<E> ProposalBatch<E> {
    /// Returns the target simulation tick.
    pub const fn target_tick(&self) -> SimulationTick {
        self.target_tick
    }

    /// Returns the preserved action attempt results.
    pub fn attempts(&self) -> &[ActionProposalResult<E>] {
        &self.attempts
    }

    /// Returns the candidate change groups.
    pub fn proposals(&self) -> &[ChangeProposal] {
        &self.proposals
    }

    /// Consumes the batch and returns its parts.
    pub fn into_parts(self) -> (
        SimulationTick,
        Vec<ActionProposalResult<E>>,
        Vec<ChangeProposal>,
    ) {
        (
            self.target_tick,
            self.attempts,
            self.proposals,
        )
    }
}

//-----------------------------------------------------
// combine_proposals
//-----------------------------------------------------

/// Combines action plans and system proposals into
/// a unified proposal batch.
///
/// Preserves action identities, prepared actions,
/// rejections, earlier failures and system provenance.
///
/// Both input batches must belong to the same simulation
/// step and have matching target ticks.
pub fn combine_proposals<E>(
    planning: PlanningBatch<E>,
    systems: SystemProposalBatch,
) -> Result<ProposalBatch<E>, ProposalBatchTickMismatch<E>> {
    if planning.target_tick() != systems.target_tick() {
        return Err(ProposalBatchTickMismatch {
            planning,
            systems,
        });
    }

    let (target_tick, results) = planning.into_parts();

    let (_, system_proposals) = systems.into_parts();

    let mut proposals = Vec::new();

    let attempts = results
        .into_iter()
        .map(|result| {
            match result {
                Ok(attempt) => {
                    let id = attempt.id();

                    Ok(attempt.map(|plan| {
                        let (action, decision) =
                            plan.into_parts();

                        match decision {
                            ActionPlanDecision::Proposed(changes) => {
                                proposals.push(
                                    ChangeProposal::new(
                                        ProposalKey::ActionAttempt(id),
                                        changes,
                                    ),
                                );

                                ActionProposal::Proposed(action)
                            }

                            ActionPlanDecision::Rejected(rejection) => {
                                ActionProposal::Rejected {
                                    action,
                                    rejection,
                                }
                            }
                        }
                    }))
                }

                Err(attempt) => Err(attempt),
            }
        })
        .collect();

    for proposal in system_proposals {
        let (system, changes) = proposal.into_parts();

        proposals.push(
            ChangeProposal::new(
                ProposalKey::System {
                    system,
                    group: 0,
                },
                changes,
            ),
        );
    }

    Ok(ProposalBatch {
        target_tick,
        attempts,
        proposals,
    })
}