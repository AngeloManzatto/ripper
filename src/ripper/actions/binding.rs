//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::{
    ActionCode,
    ActionIntent,
};

//-----------------------------------------------------
// ActionBinding
//-----------------------------------------------------

/// Associates a numerical action code with a strongly
/// typed action intention.
///
/// Represents a configurable translation within an
/// action vocabulary.
///
/// Does not impose a global meaning on an action code,
/// validate actor capabilities or execute the intention.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActionBinding {
    code: ActionCode,
    intent: ActionIntent,
}

//-----------------------------------------------------
// ActionBinding impl
//-----------------------------------------------------

impl ActionBinding {
    /// Creates an association between an action code
    /// and its intended meaning.
    pub const fn new(
        code: ActionCode,
        intent: ActionIntent,
    ) -> Self {
        Self { code, intent }
    }

    /// Returns the numerical action code.
    pub const fn code(self) -> ActionCode {
        self.code
    }

    /// Returns the intention associated with the code.
    pub const fn intent(self) -> ActionIntent {
        self.intent
    }
}