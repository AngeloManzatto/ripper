//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::schema::{
    PayloadSchema,
    SchemaField,
    ValueType,
};

use crate::ripper::payload::{
    validate_payload,
    Payload,
    PayloadValidationError,
    RuntimeList,
    RuntimeValue,
};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn schema(fields: &[(&str, ValueType)]) -> PayloadSchema {
    PayloadSchema::new(
        fields.iter().map(|(name, value_type)| {
            SchemaField::new(
                *name,
                value_type.clone(),
            ).unwrap()
        })
    ).unwrap()
}

//-----------------------------------------------------
// Valid Payloads
//-----------------------------------------------------

#[test]
fn payload_validation_accepts_matching_fields() {
    let schema = schema(&[
        ("amount", ValueType::Integer),
        ("active", ValueType::Boolean),
    ]);

    let payload = Payload::new([
        ("active", RuntimeValue::Boolean(true)),
        ("amount", RuntimeValue::Integer(42)),
    ]).unwrap();

    assert_eq!(
        validate_payload(&schema, &payload),
        Ok(())
    );
}

#[test]
fn payload_validation_accepts_empty_schema_and_payload() {
    let schema = schema(&[]);
    let payload = Payload::default();

    assert_eq!(
        validate_payload(&schema, &payload),
        Ok(())
    );
}

//-----------------------------------------------------
// Invalid Payloads
//-----------------------------------------------------

#[test]
fn payload_validation_reports_missing_fields() {
    let schema = schema(&[
        ("amount", ValueType::Integer),
    ]);

    let payload = Payload::default();

    assert_eq!(
        validate_payload(&schema, &payload),
        Err(vec![
            PayloadValidationError::MissingField {
                field: "amount".to_string(),
            },
        ])
    );
}

#[test]
fn payload_validation_reports_unexpected_fields() {
    let schema = schema(&[]);

    let payload = Payload::new([
        ("amount", RuntimeValue::Integer(42)),
    ]).unwrap();

    assert_eq!(
        validate_payload(&schema, &payload),
        Err(vec![
            PayloadValidationError::UnexpectedField {
                field: "amount".to_string(),
            },
        ])
    );
}

#[test]
fn payload_validation_rejects_incorrect_types() {
    let schema = schema(&[
        ("amount", ValueType::Integer),
    ]);

    let payload = Payload::new([
        ("amount", RuntimeValue::Text("42".to_string())),
    ]).unwrap();

    assert_eq!(
        validate_payload(&schema, &payload),
        Err(vec![
            PayloadValidationError::TypeMismatch {
                field: "amount".to_string(),
                expected: ValueType::Integer,
                actual: ValueType::Text,
            },
        ])
    );
}

//-----------------------------------------------------
// Error Accumulation
//-----------------------------------------------------

#[test]
fn payload_validation_accumulates_errors_deterministically() {
    let schema = schema(&[
        ("wrong", ValueType::Integer),
        ("missing", ValueType::Boolean),
        ("valid", ValueType::Text),
    ]);

    let payload = Payload::new([
        ("z_extra", RuntimeValue::Integer(1)),
        ("wrong", RuntimeValue::Boolean(true)),
        ("valid", RuntimeValue::Text("hello".to_string())),
        ("a_extra", RuntimeValue::Integer(2)),
    ]).unwrap();

    assert_eq!(
        validate_payload(&schema, &payload),
        Err(vec![
            PayloadValidationError::MissingField {
                field: "missing".to_string(),
            },

            PayloadValidationError::TypeMismatch {
                field: "wrong".to_string(),
                expected: ValueType::Integer,
                actual: ValueType::Boolean,
            },

            PayloadValidationError::UnexpectedField {
                field: "a_extra".to_string(),
            },

            PayloadValidationError::UnexpectedField {
                field: "z_extra".to_string(),
            },
        ])
    );
}

//-----------------------------------------------------
// List Validation
//-----------------------------------------------------

#[test]
fn payload_validation_accepts_matching_nested_lists() {
    let inner = RuntimeList::new(
        ValueType::Integer,
        vec![RuntimeValue::Integer(42)],
    ).unwrap();

    let outer = RuntimeList::new(
        ValueType::list(ValueType::Integer),
        vec![RuntimeValue::List(inner)],
    ).unwrap();

    let schema = schema(&[
        (
            "values",
            ValueType::list(
                ValueType::list(ValueType::Integer)
            ),
        ),
    ]);

    let payload = Payload::new([
        ("values", RuntimeValue::List(outer)),
    ]).unwrap();

    assert_eq!(
        validate_payload(&schema, &payload),
        Ok(())
    );
}

#[test]
fn payload_validation_rejects_incompatible_empty_lists() {
    let schema = schema(&[
        ("values", ValueType::list(ValueType::Integer)),
    ]);

    let list = RuntimeList::new(
        ValueType::Boolean,
        vec![],
    ).unwrap();

    let payload = Payload::new([
        ("values", RuntimeValue::List(list)),
    ]).unwrap();

    assert_eq!(
        validate_payload(&schema, &payload),
        Err(vec![
            PayloadValidationError::TypeMismatch {
                field: "values".to_string(),

                expected: ValueType::list(
                    ValueType::Integer
                ),

                actual: ValueType::list(
                    ValueType::Boolean
                ),
            },
        ])
    );
}