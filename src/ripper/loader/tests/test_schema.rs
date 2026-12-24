//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::core::schema::ValueType;

use crate::ripper::loader::schema::{
    SchemaFieldRaw,
    ValueTypeRaw,
    validate_payload_schema,
};

use crate::ripper::loader::kinds::action::build::build_action;
use crate::ripper::loader::kinds::event::build::build_event;

//-----------------------------------------------------
// List Deserialization
//-----------------------------------------------------

#[test]
fn raw_schema_accepts_list_types() {
    let text = r#"
    {
        "name": "affected_entities",
        "type": {"list": "entity_id"}
    }
    "#;

    let raw: SchemaFieldRaw =
        serde_json::from_str(text).unwrap();

    assert_eq!(
        raw.value_type,
        ValueTypeRaw::List(
            Box::new(ValueTypeRaw::EntityId)
        )
    );
}

#[test]
fn raw_schema_accepts_nested_list_types() {
    let text = r#"
    {
        "name": "paths",
        "type": {
            "list": {"list": "position"}
        }
    }
    "#;

    let raw: SchemaFieldRaw =
        serde_json::from_str(text).unwrap();

    let value_type = ValueType::from(&raw.value_type);

    assert_eq!(
        value_type,
        ValueType::list(
            ValueType::list(ValueType::Position)
        )
    );
}

#[test]
fn raw_schema_rejects_invalid_list_types() {
    let examples = [
        r#"{"name":"items","type":"list"}"#,

        r#"{"name":"items","type":{"list":null}}"#,

        r#"{"name":"items","type":{"list":"unknown"}}"#,

        r#"{"name":"items","type":{"list":{}}}"#,
    ];

    for text in examples {
        assert!(
            serde_json::from_str::<SchemaFieldRaw>(text)
                .is_err()
        );
    }
}

//-----------------------------------------------------
// List Schema Validation
//-----------------------------------------------------

#[test]
fn shared_schema_validation_preserves_list_types() {
    let text = r#"
    [
        {
            "name": "actors",
            "type": {"list": "entity_id"}
        },
        {
            "name": "paths",
            "type": {"list": {"list": "position"}}
        }
    ]
    "#;

    let raw: Vec<SchemaFieldRaw> =
        serde_json::from_str(text).unwrap();

    let mut errors = Vec::new();

    let schema = validate_payload_schema(
        &raw,
        Path::new("schema.json"),
        &mut errors,
    ).unwrap();

    assert!(errors.is_empty());

    assert_eq!(
        schema.field_type("actors"),
        Some(&ValueType::list(ValueType::EntityId))
    );

    assert_eq!(
        schema.field_type("paths"),
        Some(&ValueType::list(
            ValueType::list(ValueType::Position)
        ))
    );
}

//-----------------------------------------------------
// Shared Consumer Integration
//-----------------------------------------------------

#[test]
fn event_and_action_builders_accept_list_schemas() {
    let text = r#"
    {
        "fields": [
            {
                "name": "targets",
                "type": {"list": "entity_id"}
            }
        ]
    }
    "#;

    let mut errors = Vec::new();

    let event = build_event(
        text,
        "base:targets_affected".to_string(),
        Path::new("event.json"),
        &mut errors,
    ).unwrap();

    let action = build_action(
        text,
        "base:affect_targets".to_string(),
        Path::new("action.json"),
        &mut errors,
    ).unwrap();

    assert!(errors.is_empty());

    assert_eq!(event.schema(), action.schema());

    assert_eq!(
        event.schema().field_type("targets"),
        Some(&ValueType::list(ValueType::EntityId))
    );
}