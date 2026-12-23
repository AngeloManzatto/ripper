//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

pub mod code;
pub mod intention;
pub mod request;
pub mod binding;
pub mod vocabulary;
pub mod resolution;
pub mod buffer;

pub use code::ActionCode;
pub use intention::ActionIntent;
pub use request::ActionRequest;
pub use binding::ActionBinding;
pub use vocabulary::{
    ActionVocabulary,
    ActionVocabularyError,
};
pub use resolution::{
    resolve_action,
    ResolvedAction,
    ActionResolutionError,
};
pub use buffer::ActionRequestBuffer;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[cfg(test)]
mod tests;
