//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

pub mod binding;
pub mod buffer;
pub mod code;
pub mod intention;
pub mod request;
pub mod resolution;
pub mod vocabulary;

pub use binding::ActionBinding;
pub use buffer::ActionRequestBuffer;
pub use code::ActionCode;
pub use intention::ActionIntent;
pub use request::ActionRequest;
pub use resolution::{ActionResolutionError, ResolvedAction, resolve_action};
pub use vocabulary::{ActionVocabulary, ActionVocabularyError};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[cfg(test)]
mod tests;
