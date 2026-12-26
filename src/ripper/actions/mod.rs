//-----------------------------------------------------
// Libraries
//-----------------------------------------------------
pub mod ids;
pub mod defined;
pub mod binding;
pub mod buffer;
pub mod code;
pub mod intention;
pub mod request;
pub mod resolution;
pub mod vocabulary;
pub mod preparation;
pub mod outcome;
pub mod attempt;


pub use defined::{
    DefinedAction,
    DefinedActionError,
    DefinedActionFailure,
};

pub use binding::ActionBinding;

pub use buffer::ActionRequestBuffer;

pub use code::ActionCode;

pub use intention::ActionIntent;

pub use request::ActionRequest;

pub use resolution::{
    ActionResolutionError, 
    ResolvedAction, 
    resolve_action
};

pub use vocabulary::{
    ActionVocabulary, 
    ActionVocabularyError
};

pub use preparation::{
    prepare_action,
    NativeAction,
    PreparedAction,
    PreparedOperation,
    ActionPreparationError,
    ActionPreparationFailure,
};

pub use outcome::{
    ActionOutcome,
    ActionOutcomeStatus,
    ActionRejection,
};

pub use ids::{
    ActionAttemptId,
    ActionAttemptIdAllocator,
};

pub use attempt::ActionAttempt;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[cfg(test)]
mod tests;
