//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::content::defs::action::ActionDef;
use crate::ripper::content::table::Named;

use crate::ripper::core::error::FileError;
use crate::ripper::core::schema::ValueType;

use crate::ripper::loader::kinds::action::build::build_action;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn build(
    text: &str,
) -> (Option<ActionDef>, Vec<FileError>) {
    let mut errors = Vec::new();

    let action = build_action(
        text,
        "base:test_action".to_string(),
        Path::new("action.json"),
        &mut errors,
    );

    (action, errors)
}

//-----------------------------------------------------
// Valid Definitions
//-----------------------------------------------------

#[test]
fn action_build_constructs_valid_definition() {
    let text = r#"
    {
        "format_version": 1,
        "fields": [
            {"name": "target", "type": "entity_id"},
            {"name": "amount", "type": "integer"}
        ]
    }
    "#;

    let (action, errors) = build(text);

    assert!(errors.is_empty());

    let action = action.unwrap();

    assert_eq!(action.name(), "base:test_action");
    assert_eq!(action.schema().len(), 2);

    assert_eq!(
        action.schema().field_type("target"),
        Some(&ValueType::EntityId)
    );

    assert_eq!(
        action.schema().field_type("amount"),
        Some(&ValueType::Integer)
    );
}

#[test]
fn action_build_accepts_empty_parameter_schema() {
    let (action, errors) = build(
        r#"{"fields": []}"#
    );

    assert!(errors.is_empty());
    assert!(action.unwrap().schema().is_empty());
}

//-----------------------------------------------------
// Invalid Definitions
//-----------------------------------------------------

#[test]
fn action_build_rejects_malformed_json() {
    let (action, errors) = build("not valid JSON");

    assert!(action.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].path.ends_with("action.json"));
}

#[test]
fn action_build_rejects_unknown_parameter_type() {
    let text = r#"
    {
        "fields": [
            {"name": "target", "type": "unknown"}
        ]
    }
    "#;

    let (action, errors) = build(text);

    assert!(action.is_none());
    assert_eq!(errors.len(), 1);
}

#[test]
fn action_build_propagates_validation_errors() {
    let text = r#"
    {
        "format_version": 999,
        "fields": [
            {"name": "target", "type": "entity_id"},
            {"name": "target", "type": "position"},
            {"name": "invalid name", "type": "text"}
        ]
    }
    "#;

    let (action, errors) = build(text);

    assert!(action.is_none());
    assert_eq!(errors.len(), 3);
}

//-----------------------------------------------------
// Error Isolation
//-----------------------------------------------------

#[test]
fn action_build_accepts_valid_definition_with_previous_errors() {
    let mut errors = vec![
        FileError::new(
            Path::new("other.json").to_path_buf(),
            "previous error".to_string(),
        ),
    ];

    let action = build_action(
        r#"{"fields": []}"#,
        "base:test_action".to_string(),
        Path::new("action.json"),
        &mut errors,
    );

    assert!(action.is_some());
    assert_eq!(errors.len(), 1);
}