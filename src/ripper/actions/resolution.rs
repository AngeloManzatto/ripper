//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::{ActionIntent, ActionRequest, ActionVocabulary};

//-----------------------------------------------------
// ResolvedAction
//-----------------------------------------------------

/// Represents an action request whose numerical code
/// has been resolved into a strongly typed intention.
///
/// Preserves the original request for diagnostics,
/// event generation and research observations.
///
/// Does not indicate that the actor is authorized,
/// the intention is permitted or the action has executed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResolvedAction {
    request: ActionRequest,
    intent: ActionIntent,
}

//-----------------------------------------------------
// ActionResolutionError
//-----------------------------------------------------

/// Indicates that an action request could not
/// be translated by the supplied action vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionResolutionError {
    /// The requested code is not bound in the vocabulary.
    UnboundCode { request: ActionRequest },
}

//-----------------------------------------------------
// ResolvedAction impl
//-----------------------------------------------------

impl ResolvedAction {
    /// Returns the original action request.
    pub const fn request(&self) -> &ActionRequest {
        &self.request
    }

    /// Returns the resolved action intention.
    pub const fn intent(&self) -> ActionIntent {
        self.intent
    }

    /// Consumes the resolved action and returns its
    /// original request and semantic intention.
    pub fn into_parts(self) -> (ActionRequest, ActionIntent) {
        (self.request, self.intent)
    }
}

//-----------------------------------------------------
// Action resolution
//-----------------------------------------------------

/// Resolves an action request using the supplied
/// action vocabulary.
///
/// Preserves the original request and associates it
/// with the corresponding typed intention.
///
/// Does not inspect or modify the world, validate
/// actor identities or authorize action execution.
pub fn resolve_action(
    vocabulary: &ActionVocabulary,
    request: ActionRequest,
) -> Result<ResolvedAction, ActionResolutionError> {
    let Some(intent) = vocabulary.resolve(request.code()) else {
        return Err(
            ActionResolutionError::UnboundCode {
                request,
            }
        );
    };

    Ok(ResolvedAction {
        request,
        intent,
    })
}