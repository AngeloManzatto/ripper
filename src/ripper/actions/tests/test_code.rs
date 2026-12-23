//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashSet;

use crate::ripper::actions::ActionCode;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn action_code_supports_minimum_value() {
    let code = ActionCode::new(0);

    assert_eq!(code.value(), 0);
}

#[test]
fn action_code_supports_maximum_value() {
    let code = ActionCode::new(255);

    assert_eq!(code.value(), 255);
}

#[test]
fn action_codes_preserve_all_numerical_values() {
    let mut codes = HashSet::new();

    for value in u8::MIN..=u8::MAX {
        let code = ActionCode::new(value);

        assert_eq!(code.value(), value);
        assert!(codes.insert(code));
    }

    assert_eq!(codes.len(), 256);
}

#[test]
fn action_codes_have_deterministic_ordering() {
    let mut codes = [
        ActionCode::new(255),
        ActionCode::new(3),
        ActionCode::new(0),
        ActionCode::new(42),
    ];

    codes.sort();

    assert_eq!(
        codes,
        [
            ActionCode::new(0),
            ActionCode::new(3),
            ActionCode::new(42),
            ActionCode::new(255),
        ]
    );
}
