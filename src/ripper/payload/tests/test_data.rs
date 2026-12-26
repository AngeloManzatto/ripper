//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::payload::{
    Payload, PayloadError, RuntimeValue,
};

//-----------------------------------------------------
// Construction and Access
//-----------------------------------------------------

#[test]
fn payload_preserves_named_values() {
    let payload = Payload::new([
        ("active", RuntimeValue::Boolean(true)),
        ("amount", RuntimeValue::Integer(42)),
    ]).unwrap();

    assert_eq!(payload.len(), 2);

    assert_eq!(
        payload.get("active"),
        Some(&RuntimeValue::Boolean(true))
    );

    assert_eq!(
        payload.get("amount"),
        Some(&RuntimeValue::Integer(42))
    );

    assert!(payload.contains_field("active"));
    assert!(!payload.contains_field("unknown"));
    assert_eq!(payload.get("unknown"), None);
}

#[test]
fn payload_supports_empty_collections() {
    let payload = Payload::default();

    assert!(payload.is_empty());
    assert_eq!(payload.len(), 0);
    assert_eq!(payload.get("unknown"), None);

    let constructed = Payload::new(
        Vec::<(String, RuntimeValue)>::new()
    ).unwrap();

    assert_eq!(payload, constructed);
}

//-----------------------------------------------------
// Duplicate Fields
//-----------------------------------------------------

#[test]
fn payload_rejects_identical_duplicate_fields() {
    let result = Payload::new([
        ("amount", RuntimeValue::Integer(42)),
        ("amount", RuntimeValue::Integer(42)),
    ]);

    assert_eq!(
        result,
        Err(PayloadError::DuplicateField(
            "amount".to_string()
        ))
    );
}

#[test]
fn payload_rejects_conflicting_duplicate_fields() {
    let result = Payload::new([
        ("amount", RuntimeValue::Integer(42)),
        ("amount", RuntimeValue::Boolean(true)),
    ]);

    assert_eq!(
        result,
        Err(PayloadError::DuplicateField(
            "amount".to_string()
        ))
    );
}

//-----------------------------------------------------
// Determinism
//-----------------------------------------------------

#[test]
fn payload_iteration_is_deterministic() {
    let payload = Payload::new([
        ("zeta", RuntimeValue::Integer(3)),
        ("alpha", RuntimeValue::Integer(1)),
        ("middle", RuntimeValue::Integer(2)),
    ]).unwrap();

    let names: Vec<_> = payload
        .iter()
        .map(|(name, _)| name)
        .collect();

    assert_eq!(
        names,
        vec!["alpha", "middle", "zeta"]
    );
}

#[test]
fn payload_equality_is_independent_of_insertion_order() {
    let first = Payload::new([
        ("a", RuntimeValue::Integer(1)),
        ("b", RuntimeValue::Integer(2)),
    ]).unwrap();

    let second = Payload::new([
        ("b", RuntimeValue::Integer(2)),
        ("a", RuntimeValue::Integer(1)),
    ]).unwrap();

    assert_eq!(first, second);
}

//-----------------------------------------------------
// Schema Independence
//-----------------------------------------------------

#[test]
fn payload_preserves_field_names_without_normalization() {
    let payload = Payload::new([
        ("actor", RuntimeValue::Integer(1)),
        ("Actor", RuntimeValue::Integer(2)),
    ]).unwrap();

    assert_eq!(payload.len(), 2);

    assert_eq!(
        payload.get("actor"),
        Some(&RuntimeValue::Integer(1))
    );

    assert_eq!(
        payload.get("Actor"),
        Some(&RuntimeValue::Integer(2))
    );
}

#[test]
fn cloning_payload_shares_underlying_runtime_values() {
    let original = Payload::new([
        ("energy", RuntimeValue::Integer(42)),
    ])
    .unwrap();

    let cloned = original.clone();

    assert_eq!(original, cloned);

    assert!(std::ptr::eq(
        original.get("energy").unwrap(),
        cloned.get("energy").unwrap(),
    ));

    drop(original);

    assert_eq!(
        cloned.get("energy"),
        Some(&RuntimeValue::Integer(42))
    );
}

#[test]
fn independently_constructed_payloads_preserve_value_equality() {
    use std::collections::HashSet;

    let first = Payload::new([
        ("energy", RuntimeValue::Integer(42)),
    ])
    .unwrap();

    let second = Payload::new([
        ("energy", RuntimeValue::Integer(42)),
    ])
    .unwrap();

    assert_eq!(first, second);

    let payloads = HashSet::from([first, second]);

    assert_eq!(payloads.len(), 1);
}