//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::core::schema::{
    PayloadSchema,
    SchemaField,
    ValueType,
};

use crate::ripper::payload::{
    Payload,
    PayloadValidationError,
    RuntimeValue,
    ValidatedPayload,
};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn amount_schema() -> PayloadSchema {
    PayloadSchema::new([
        SchemaField::new(
            "amount",
            ValueType::Integer,
        ).unwrap(),
    ]).unwrap()
}

fn amount_payload(amount: i64) -> Payload {
    Payload::new([
        ("amount", RuntimeValue::Integer(amount)),
    ]).unwrap()
}

//-----------------------------------------------------
// Construction
//-----------------------------------------------------

#[test]
fn validated_payload_accepts_compatible_data() {
    let schema = Arc::new(amount_schema());

    let validated = ValidatedPayload::new(
        Arc::clone(&schema),
        amount_payload(42),
    ).unwrap();

    assert_eq!(
        validated.schema(),
        schema.as_ref()
    );

    assert_eq!(
        validated.payload().get("amount"),
        Some(&RuntimeValue::Integer(42))
    );
}

#[test]
fn validated_payload_rejects_incompatible_data() {
    let schema = Arc::new(amount_schema());

    let result = ValidatedPayload::new(
        schema,
        Payload::default(),
    );

    assert_eq!(
        result,
        Err(vec![
            PayloadValidationError::MissingField {
                field: "amount".to_string(),
            },
        ])
    );
}

#[test]
fn validated_payload_accepts_empty_schema_and_data() {
    let schema = PayloadSchema::new(
        Vec::<SchemaField>::new()
    ).unwrap();

    let validated = ValidatedPayload::new(
        Arc::new(schema),
        Payload::default(),
    ).unwrap();

    assert!(validated.schema().is_empty());
    assert!(validated.payload().is_empty());
}

//-----------------------------------------------------
// Schema Compatibility
//-----------------------------------------------------

#[test]
fn validated_payload_checks_schema_compatibility() {
    let validated = ValidatedPayload::new(
        Arc::new(amount_schema()),
        amount_payload(42),
    ).unwrap();

    let equivalent = amount_schema();

    let incompatible = PayloadSchema::new([
        SchemaField::new(
            "amount",
            ValueType::Boolean,
        ).unwrap(),
    ]).unwrap();

    assert!(validated.matches_schema(&equivalent));

    assert!(
        !validated.matches_schema(&incompatible)
    );
}

//-----------------------------------------------------
// Schema Sharing
//-----------------------------------------------------

#[test]
fn validated_payloads_share_schema_allocations() {
    let schema = Arc::new(amount_schema());

    let first = ValidatedPayload::new(
        Arc::clone(&schema),
        amount_payload(10),
    ).unwrap();

    let second = ValidatedPayload::new(
        Arc::clone(&schema),
        amount_payload(20),
    ).unwrap();

    // Release the original schema handle.
    drop(schema);

    // Both payloads still reference the same allocation.
    assert!(std::ptr::eq(
        first.schema(),
        second.schema()
    ));

    // Their actual data remains independent.
    assert_ne!(
        first.payload(),
        second.payload()
    );
}

#[test]
fn recoverable_validation_preserves_rejected_payload() {
    let schema = Arc::new(amount_schema());

    let payload = Payload::new([
        ("amount", RuntimeValue::Boolean(true)),
    ]).unwrap();

    let failure = ValidatedPayload::new_recoverable(
        schema,
        payload.clone(),
    ).unwrap_err();

    assert_eq!(failure.payload, payload);

    assert_eq!(
        failure.errors,
        vec![
            PayloadValidationError::TypeMismatch {
                field: "amount".to_string(),
                expected: ValueType::Integer,
                actual: ValueType::Boolean,
            },
        ]
    );
}