//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeMap;

use super::{
    ActionBinding,
    ActionCode,
    ActionIntent,
};

//-----------------------------------------------------
// ActionVocabularyError
//-----------------------------------------------------

/// Indicates that an action vocabulary could not
/// be constructed successfully.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionVocabularyError {
    /// The same action code appears more than once.
    DuplicateCode(ActionCode),
}

//-----------------------------------------------------
// ActionVocabulary
//-----------------------------------------------------

/// An immutable collection of numerical action codes
/// and their associated intentions.
///
/// Every code has at most one binding.
///
/// Supports deterministic iteration in ascending
/// numerical code order.
///
/// Does not validate actor capabilities, determine
/// action legality or execute intentions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionVocabulary {
    bindings: BTreeMap<ActionCode, ActionIntent>,
}

//-----------------------------------------------------
// ActionVocabulary impl
//-----------------------------------------------------

impl ActionVocabulary {
    /// Constructs a vocabulary from a collection
    /// of action bindings.
    ///
    /// Rejects duplicate codes, regardless of whether
    /// their associated intentions are identical.
    pub fn new(
        bindings: impl IntoIterator<Item = ActionBinding>,
    ) -> Result<Self, ActionVocabularyError> {
        let mut entries = BTreeMap::new();

        for binding in bindings {
            let code = binding.code();
            let intent = binding.intent();

            if entries.insert(code, intent).is_some() {
                return Err(
                    ActionVocabularyError::DuplicateCode(code)
                );
            }
        }

        Ok(Self {
            bindings: entries,
        })
    }
}

//-----------------------------------------------------
// ActionVocabulary Queries
//-----------------------------------------------------

impl ActionVocabulary {
    /// Returns the number of configured action bindings.
    pub fn len(&self) -> usize {
        self.bindings.len()
    }

    /// Returns whether the vocabulary has no bindings.
    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
    }

    /// Resolves an action code into its configured
    /// intention.
    ///
    /// Returns None if the code is not bound.
    pub fn resolve(
        &self,
        code: ActionCode,
    ) -> Option<ActionIntent> {
        self.bindings.get(&code).copied()
    }

    /// Iterates over bindings in ascending numerical
    /// action code order.
    pub fn iter(
        &self,
    ) -> impl Iterator<Item = ActionBinding> + '_ {
        self.bindings
            .iter()
            .map(|(&code, &intent)| {
                ActionBinding::new(code, intent)
            })
    }
}