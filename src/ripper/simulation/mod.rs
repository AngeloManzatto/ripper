//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

pub mod simulation;
pub mod batch;
pub mod selection;
pub mod policy;
pub mod phase;
pub mod schedule;
pub mod vocabulary;
pub mod resolution;
pub mod preparation;
pub mod plan;
pub mod planning;
pub mod native;
pub mod movement_policy;
pub mod systems;
pub mod conflict;

pub use simulation::{
    Simulation,
    ActionSubmissionError,
    CommittedStep,
    StepCommitError,
    StepExecutionError,
};

pub use batch::{
    StepBatch,
    StepBatchError,
};

pub use selection::{
    StepSelection,
    StepSelectionError,
};

pub use policy::{
    SelectionPolicy,
    SelectAll,
};

pub use phase::StepPhase;

pub use vocabulary::ActionVocabularyProvider;

pub use resolution::{
    AttemptResolutionError,
    AttemptResolutionResult,
    ResolutionBatch,
    resolve_selection,
};

pub use preparation::{
    AttemptPreparationError,
    AttemptPreparationResult,
    PreparationBatch,
    prepare_batch,
};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[cfg(test)]
mod tests;
