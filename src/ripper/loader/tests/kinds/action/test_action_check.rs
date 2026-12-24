//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::core::error::FileError;
use crate::ripper::core::schema::{
    PayloadSchema, ValueType,
};

use crate::ripper::loader::kinds::action::check::validate_action;
use crate::ripper::loader::kinds::action::raw::ActionRaw;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn validate(
    text: &str,
) -> (Option<PayloadSchema>, Vec<FileError>) {
    let raw: ActionRaw = serde_json::from_str(text).unwrap();

    let mut errors = Vec::new();

    let schema = validate_action(
        &raw,
        Path::new("action.json"),
        &mut errors,
    );

    (schema, errors)
}

//-----------------------------------------------------
// Valid Actions
//-----------------------------------------------------

#[test]
fn action_check_accepts_valid_parameter_schema() {
    let text = r#"
    {
        "format_version": 1,
        "fields": [
            {"name": "target", "type": "entity_id"},
            {"name": "amount", "type": "integer"}
        ]
    }
    "#;

    let (schema, errors) = validate(text);

    assert!(errors.is_empty());

    let schema = schema.unwrap();

    assert_eq!(schema.len(), 2);

    assert_eq!(
        schema.field_type("target"),
        Some(&ValueType::EntityId)
    );

    assert_eq!(
        schema.field_type("amount"),
        Some(&ValueType::Integer)
    );
}

#[test]
fn action_check_accepts_empty_parameter_schema() {
    let (schema, errors) = validate(
        r#"{"fields": []}"#
    );

    assert!(errors.is_empty());
    assert!(schema.unwrap().is_empty());
}

//-----------------------------------------------------
// Invalid Actions
//-----------------------------------------------------

#[test]
fn action_check_rejects_invalid_parameter_name() {
    let text = r#"
    {
        "fields": [
            {"name": "invalid name", "type": "text"}
        ]
    }
    "#;

    let (schema, errors) = validate(text);

    assert!(schema.is_none());
    assert_eq!(errors.len(), 1);
}

#[test]
fn action_check_rejects_duplicate_parameters() {
    let text = r#"
    {
        "fields": [
            {"name": "target", "type": "entity_id"},
            {"name": "target", "type": "position"}
        ]
    }
    "#;

    let (schema, errors) = validate(text);

    assert!(schema.is_none());
    assert_eq!(errors.len(), 1);
}

#[test]
fn action_check_accumulates_multiple_errors() {
    let text = r#"
    {
        "format_version": 999,
        "fields": [
            {"name": "target", "type": "entity_id"},
            {"name": "target", "type": "entity_id"},
            {"name": "invalid name", "type": "text"}
        ]
    }
    "#;

    let (schema, errors) = validate(text);

    assert!(schema.is_none());
    assert_eq!(errors.len(), 3);
}

//-----------------------------------------------------
// Error Isolation
//-----------------------------------------------------

#[test]
fn action_check_ignores_preexisting_errors() {
    let raw: ActionRaw =
        serde_json::from_str(r#"{"fields": []}"#).unwrap();

    let mut errors = vec![
        FileError::new(
            Path::new("other.json").to_path_buf(),
            "previous error".to_string(),
        ),
    ];

    let schema = validate_action(
        &raw,
        Path::new("action.json"),
        &mut errors,
    );

    assert!(schema.is_some());
    assert_eq!(errors.len(), 1);
}