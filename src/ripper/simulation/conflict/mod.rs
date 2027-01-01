//-----------------------------------------------------
// Modules
//-----------------------------------------------------

mod proposal;
mod batch;
mod policy;
mod evaluation;
mod writes;
mod policies;

//-----------------------------------------------------
// Public API
//-----------------------------------------------------

pub use proposal::{
    ChangeProposal,
    ProposalKey,
};

pub use batch::{
    ActionProposal,
    ActionProposalResult,
    ProposalBatch,
    ProposalBatchTickMismatch,
    combine_proposals,
};

pub use policy::{
    ConflictPolicy,
    ProposalRejection,
};

pub use evaluation::{
    ConflictEvaluationError,
    PolicyResolution,
    evaluate_conflict_policy,
    resolve_conflict_policy,
};

pub use writes::{
    WriteClaim,
    CompetingWrite,
    competing_writes,
};

pub use policies::{
    RejectCompetingWrites,
    RejectNewOverlaps,
};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[cfg(test)]
mod tests;