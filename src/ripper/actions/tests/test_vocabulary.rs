//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::{
    ActionBinding,
    ActionCode,
    ActionIntent,
    ActionVocabulary,
    ActionVocabularyError,
};

use crate::ripper::core::position::Offset;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn empty_vocabulary_has_no_bindings() {
    let vocabulary = ActionVocabulary::new([]).unwrap();

    assert!(vocabulary.is_empty());
    assert_eq!(vocabulary.len(), 0);
    assert_eq!(vocabulary.iter().count(), 0);

    assert_eq!(
        vocabulary.resolve(ActionCode::new(0)),
        None
    );
}

#[test]
fn vocabulary_resolves_configured_actions() {
    let movement = ActionIntent::Move {
        offset: Offset::new(0, 1),
    };

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(0),
            movement,
        ),
        ActionBinding::new(
            ActionCode::new(255),
            ActionIntent::Wait,
        ),
    ])
    .unwrap();

    assert_eq!(vocabulary.len(), 2);
    assert!(!vocabulary.is_empty());

    assert_eq!(
        vocabulary.resolve(ActionCode::new(0)),
        Some(movement)
    );

    assert_eq!(
        vocabulary.resolve(ActionCode::new(255)),
        Some(ActionIntent::Wait)
    );

    assert_eq!(
        vocabulary.resolve(ActionCode::new(1)),
        None
    );
}

#[test]
fn vocabulary_rejects_conflicting_duplicate_codes() {
    let code = ActionCode::new(7);

    let result = ActionVocabulary::new([
        ActionBinding::new(
            code,
            ActionIntent::Wait,
        ),
        ActionBinding::new(
            code,
            ActionIntent::Move {
                offset: Offset::new(1, 0),
            },
        ),
    ]);

    assert_eq!(
        result,
        Err(ActionVocabularyError::DuplicateCode(code))
    );
}

#[test]
fn vocabulary_rejects_identical_duplicate_bindings() {
    let code = ActionCode::new(12);

    let binding = ActionBinding::new(
        code,
        ActionIntent::Wait,
    );

    let result = ActionVocabulary::new([
        binding,
        binding,
    ]);

    assert_eq!(
        result,
        Err(ActionVocabularyError::DuplicateCode(code))
    );
}

#[test]
fn vocabulary_accepts_action_aliases() {
    let intent = ActionIntent::Move {
        offset: Offset::new(-1, 0),
    };

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(10),
            intent,
        ),
        ActionBinding::new(
            ActionCode::new(20),
            intent,
        ),
    ])
    .unwrap();

    assert_eq!(vocabulary.len(), 2);

    assert_eq!(
        vocabulary.resolve(ActionCode::new(10)),
        Some(intent)
    );

    assert_eq!(
        vocabulary.resolve(ActionCode::new(20)),
        Some(intent)
    );
}

#[test]
fn vocabulary_iterates_in_numerical_code_order() {
    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(255),
            ActionIntent::Wait,
        ),
        ActionBinding::new(
            ActionCode::new(7),
            ActionIntent::Wait,
        ),
        ActionBinding::new(
            ActionCode::new(0),
            ActionIntent::Wait,
        ),
    ])
    .unwrap();

    let codes: Vec<_> = vocabulary
        .iter()
        .map(|binding| binding.code().value())
        .collect();

    assert_eq!(codes, vec![0, 7, 255]);
}

#[test]
fn vocabularies_can_assign_different_meanings() {
    let code = ActionCode::new(0);

    let movement = ActionIntent::Move {
        offset: Offset::new(0, 1),
    };

    let vocabulary_a = ActionVocabulary::new([
        ActionBinding::new(
            code,
            ActionIntent::Wait,
        ),
    ])
    .unwrap();

    let vocabulary_b = ActionVocabulary::new([
        ActionBinding::new(code, movement),
    ])
    .unwrap();

    assert_eq!(
        vocabulary_a.resolve(code),
        Some(ActionIntent::Wait)
    );

    assert_eq!(
        vocabulary_b.resolve(code),
        Some(movement)
    );
}

#[test]
fn vocabulary_supports_all_256_action_codes() {
    let bindings = (u8::MIN..=u8::MAX)
        .map(|value| {
            ActionBinding::new(
                ActionCode::new(value),
                ActionIntent::Wait,
            )
        });

    let vocabulary =
        ActionVocabulary::new(bindings).unwrap();

    assert_eq!(vocabulary.len(), 256);

    for value in u8::MIN..=u8::MAX {
        assert_eq!(
            vocabulary.resolve(ActionCode::new(value)),
            Some(ActionIntent::Wait)
        );
    }
}

