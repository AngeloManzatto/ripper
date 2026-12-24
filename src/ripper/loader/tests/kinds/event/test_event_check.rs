//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::core::error::FileError;
use crate::ripper::core::schema::{PayloadSchema, ValueType};

use crate::ripper::loader::kinds::event::check::validate_event;
use crate::ripper::loader::kinds::event::raw::EventRaw;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn validate(text: &str) -> (Option<PayloadSchema>, Vec<FileError>) {
    let raw: EventRaw = serde_json::from_str(text).unwrap();

    let mut errors = Vec::new();

    let schema = validate_event(&raw, Path::new("event.json"), &mut errors);

    (schema, errors)
}

//-----------------------------------------------------
// Valid Events
//-----------------------------------------------------

#[test]
fn event_check_accepts_valid_schema() {
    let text = r#"
    {
        "format_version": 1,
        "fields": [
            {"name": "actor", "type": "entity_id"},
            {"name": "active", "type": "boolean"}
        ]
    }
    "#;

    let (schema, errors) = validate(text);

    assert!(errors.is_empty());

    let schema = schema.unwrap();

    assert_eq!(schema.len(), 2);

    assert_eq!(schema.field_type("actor"), Some(&ValueType::EntityId));

    assert_eq!(schema.field_type("active"), Some(&ValueType::Boolean));
}

#[test]
fn event_check_accepts_empty_schema() {
    let (schema, errors) = validate(r#"{"fields": []}"#);

    assert!(errors.is_empty());
    assert!(schema.unwrap().is_empty());
}

//-----------------------------------------------------
// Invalid Events
//-----------------------------------------------------

#[test]
fn event_check_rejects_invalid_field_name() {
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
fn event_check_rejects_duplicate_fields() {
    let text = r#"
    {
        "fields": [
            {"name": "actor", "type": "entity_id"},
            {"name": "actor", "type": "integer"}
        ]
    }
    "#;

    let (schema, errors) = validate(text);

    assert!(schema.is_none());
    assert_eq!(errors.len(), 1);
}

#[test]
fn event_check_accumulates_multiple_errors() {
    let text = r#"
    {
        "format_version": 999,
        "fields": [
            {"name": "actor", "type": "entity_id"},
            {"name": "actor", "type": "entity_id"},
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
fn event_check_ignores_preexisting_errors() {
    let raw: EventRaw = serde_json::from_str(r#"{"fields": []}"#).unwrap();

    let mut errors = vec![FileError::new(
        Path::new("other.json").to_path_buf(),
        "previous error".to_string(),
    )];

    let schema = validate_event(&raw, Path::new("event.json"), &mut errors);

    assert!(schema.is_some());
    assert_eq!(errors.len(), 1);
}
