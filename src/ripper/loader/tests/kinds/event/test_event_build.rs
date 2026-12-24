//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::content::defs::event::EventDef;
use crate::ripper::content::table::Named;

use crate::ripper::core::error::FileError;
use crate::ripper::core::schema::ValueType;

use crate::ripper::loader::kinds::event::build::build_event;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn build(text: &str) -> (Option<EventDef>, Vec<FileError>) {
    let mut errors = Vec::new();

    let event = build_event(
        text,
        "base:test_event".to_string(),
        Path::new("event.json"),
        &mut errors,
    );

    (event, errors)
}

//-----------------------------------------------------
// Valid Definitions
//-----------------------------------------------------

#[test]
fn event_build_constructs_valid_definition() {
    let text = r#"
    {
        "format_version": 1,
        "fields": [
            {"name": "actor", "type": "entity_id"},
            {"name": "location", "type": "location"},
            {"name": "active", "type": "boolean"}
        ]
    }
    "#;

    let (event, errors) = build(text);

    assert!(errors.is_empty());

    let event = event.unwrap();

    assert_eq!(event.name(), "base:test_event");
    assert_eq!(event.schema().len(), 3);

    assert_eq!(
        event.schema().field_type("actor"),
        Some(&ValueType::EntityId)
    );

    assert_eq!(
        event.schema().field_type("location"),
        Some(&ValueType::Location)
    );

    assert_eq!(
        event.schema().field_type("active"),
        Some(&ValueType::Boolean)
    );
}

#[test]
fn event_build_accepts_empty_schema() {
    let (event, errors) = build(r#"{"fields": []}"#);

    assert!(errors.is_empty());
    assert!(event.unwrap().schema().is_empty());
}

//-----------------------------------------------------
// Invalid Definitions
//-----------------------------------------------------

#[test]
fn event_build_rejects_malformed_json() {
    let (event, errors) = build("not valid JSON");

    assert!(event.is_none());
    assert_eq!(errors.len(), 1);
}

#[test]
fn event_build_rejects_unknown_value_type() {
    let text = r#"
    {
        "fields": [
            {"name": "actor", "type": "unknown"}
        ]
    }
    "#;

    let (event, errors) = build(text);

    assert!(event.is_none());
    assert_eq!(errors.len(), 1);
}

#[test]
fn event_build_propagates_validation_errors() {
    let text = r#"
    {
        "format_version": 999,
        "fields": [
            {"name": "actor", "type": "entity_id"},
            {"name": "actor", "type": "integer"},
            {"name": "invalid name", "type": "text"}
        ]
    }
    "#;

    let (event, errors) = build(text);

    assert!(event.is_none());
    assert_eq!(errors.len(), 3);
}

//-----------------------------------------------------
// Error Isolation
//-----------------------------------------------------

#[test]
fn event_build_accepts_valid_definition_with_previous_errors() {
    let mut errors = vec![FileError::new(
        Path::new("other.json").to_path_buf(),
        "previous error".to_string(),
    )];

    let event = build_event(
        r#"{"fields": []}"#,
        "base:test_event".to_string(),
        Path::new("event.json"),
        &mut errors,
    );

    assert!(event.is_some());
    assert_eq!(errors.len(), 1);
}
