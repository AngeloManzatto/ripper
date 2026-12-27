//-----------------------------------------------------
// Modules
//-----------------------------------------------------

mod proposal;
mod batch;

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

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[cfg(test)]
mod tests;