//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::ActionVocabulary;

use crate::ripper::world::ids::EntityId;
use crate::ripper::world::world::World;

//-----------------------------------------------------
// ActionVocabularyProvider
//-----------------------------------------------------

/// Provides the contextual action vocabulary associated
/// with an actor in the current simulation state.
///
/// Vocabulary selection does not determine whether
/// an action is permitted by gameplay rules.
pub trait ActionVocabularyProvider {
    fn vocabulary_for<'a>(
        &'a self,
        world: &'a World,
        actor: EntityId,
    ) -> Option<&'a ActionVocabulary>;
}

//-----------------------------------------------------
// ActionVocabularyProvider impl
//-----------------------------------------------------

/// A standalone vocabulary may be used as a uniform
/// provider for all actors.
impl ActionVocabularyProvider for ActionVocabulary {
    fn vocabulary_for<'a>(
        &'a self,
        _world: &'a World,
        _actor: EntityId,
    ) -> Option<&'a ActionVocabulary> {
        Some(self)
    }
}