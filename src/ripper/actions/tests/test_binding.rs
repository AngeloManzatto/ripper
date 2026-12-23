//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::{
    ActionBinding,
    ActionCode,
    ActionIntent,
};

use crate::ripper::core::position::Offset;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn action_binding_preserves_code_and_intent() {
    let code = ActionCode::new(42);

    let intent = ActionIntent::Move {
        offset: Offset::new(-2, 3),
    };

    let binding = ActionBinding::new(code, intent);

    assert_eq!(binding.code(), code);
    assert_eq!(binding.intent(), intent);
}

#[test]
fn action_zero_can_represent_movement() {
    let intent = ActionIntent::Move {
        offset: Offset::new(0, 1),
    };

    let binding = ActionBinding::new(
        ActionCode::new(0),
        intent,
    );

    assert_eq!(binding.intent(), intent);
    assert_ne!(binding.intent(), ActionIntent::Wait);
}

#[test]
fn same_code_can_have_different_bindings() {
    let code = ActionCode::new(7);

    let first = ActionBinding::new(
        code,
        ActionIntent::Wait,
    );

    let second = ActionBinding::new(
        code,
        ActionIntent::Move {
            offset: Offset::new(1, 0),
        },
    );

    assert_eq!(first.code(), second.code());
    assert_ne!(first.intent(), second.intent());
    assert_ne!(first, second);
}

#[test]
fn different_codes_can_share_an_intention() {
    let intent = ActionIntent::Move {
        offset: Offset::new(0, -1),
    };

    let first = ActionBinding::new(
        ActionCode::new(10),
        intent,
    );

    let second = ActionBinding::new(
        ActionCode::new(20),
        intent,
    );

    assert_ne!(first.code(), second.code());
    assert_eq!(first.intent(), second.intent());
    assert_ne!(first, second);
}