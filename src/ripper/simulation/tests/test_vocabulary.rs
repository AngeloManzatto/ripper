//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashMap;
use std::sync::Arc;

use crate::ripper::actions::{
    ActionBinding,
    ActionCode,
    ActionIntent,
    ActionRequest,
    ActionVocabulary,
    resolve_action,
};

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::Offset;

use crate::ripper::simulation::ActionVocabularyProvider;

use crate::ripper::world::ids::EntityId;
use crate::ripper::world::world::World;

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn test_world() -> World {
    let registry = Arc::new(
        Registry::new(RegistryDefs::default())
    );

    World::new(registry)
}

fn test_actor() -> EntityId {
    let mut authority = NamespaceAuthority::new();

    EntityId::new(
        authority.allocate().unwrap().id(),
        0,
    )
}

fn test_vocabulary(intent: ActionIntent) -> ActionVocabulary {
    ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(1),
            intent,
        ),
    ])
    .unwrap()
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn standalone_vocabulary_can_provide_shared_bindings() {
    let world = test_world();

    let vocabulary = test_vocabulary(
        ActionIntent::Wait
    );

    let actor_a = test_actor();
    let actor_b = test_actor();

    let first = vocabulary
        .vocabulary_for(&world, actor_a)
        .unwrap();

    let second = vocabulary
        .vocabulary_for(&world, actor_b)
        .unwrap();

    assert!(std::ptr::eq(first, second));
    assert!(std::ptr::eq(first, &vocabulary));
}

//-----------------------------------------------------
// ActorVocabularies
//-----------------------------------------------------

struct ActorVocabularies {
    vocabularies: HashMap<EntityId, ActionVocabulary>,
}

//-----------------------------------------------------
// ActorVocabularies impl
//-----------------------------------------------------

impl ActionVocabularyProvider for ActorVocabularies {
    fn vocabulary_for<'a>(
        &'a self,
        _world: &'a World,
        actor: EntityId,
    ) -> Option<&'a ActionVocabulary> {
        self.vocabularies.get(&actor)
    }
}

#[test]
fn actor_specific_vocabularies_resolve_same_code_differently() {
    let world = test_world();

    let actor_a = test_actor();
    let actor_b = test_actor();

    let movement = ActionIntent::Move {
        offset: Offset::new(0, 1),
    };

    let provider = ActorVocabularies {
        vocabularies: HashMap::from([
            (
                actor_a,
                test_vocabulary(ActionIntent::Wait),
            ),
            (
                actor_b,
                test_vocabulary(movement),
            ),
        ]),
    };

    let vocabulary_a = provider
        .vocabulary_for(&world, actor_a)
        .unwrap();

    let vocabulary_b = provider
        .vocabulary_for(&world, actor_b)
        .unwrap();

    let code = ActionCode::new(1);

    let first = resolve_action(
        vocabulary_a,
        ActionRequest::new(actor_a, code),
    )
    .unwrap();

    let second = resolve_action(
        vocabulary_b,
        ActionRequest::new(actor_b, code),
    )
    .unwrap();

    assert_eq!(first.intent(), ActionIntent::Wait);
    assert_eq!(second.intent(), movement);
}

#[test]
fn provider_can_report_missing_actor_vocabulary() {
    let world = test_world();

    let actor = test_actor();

    let provider = ActorVocabularies {
        vocabularies: HashMap::new(),
    };

    assert!(
        provider.vocabulary_for(&world, actor).is_none()
    );
}

