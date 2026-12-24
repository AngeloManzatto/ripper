//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::loader::kinds::event::raw::EventRaw;
use crate::ripper::loader::schema::ValueTypeRaw;

//-----------------------------------------------------
// Deserialization
//-----------------------------------------------------

#[test]
fn event_raw_deserializes_supported_value_types() {
    let text = r#"
    {
        "format_version": 1,
        "description": "Test event",
        "fields": [
            {"name": "active", "type": "boolean"},
            {"name": "amount", "type": "integer"},
            {"name": "message", "type": "text"},
            {"name": "actor", "type": "entity_id"},
            {"name": "level", "type": "level_id"},
            {"name": "position", "type": "position"},
            {"name": "location", "type": "location"}
        ]
    }
    "#;

    let raw: EventRaw = serde_json::from_str(text).unwrap();

    assert_eq!(raw.format_version, Some(1));
    assert_eq!(raw.description.as_deref(), Some("Test event"));
    assert_eq!(raw.fields.len(), 7);

    let types: Vec<_> = raw.fields.iter().map(|field| &field.value_type).collect();

    assert_eq!(
        types,
        vec![
            &ValueTypeRaw::Boolean,
            &ValueTypeRaw::Integer,
            &ValueTypeRaw::Text,
            &ValueTypeRaw::EntityId,
            &ValueTypeRaw::LevelId,
            &ValueTypeRaw::Position,
            &ValueTypeRaw::Location,
        ]
    );

    assert_eq!(raw.fields[3].name, "actor");
}

#[test]
fn event_raw_accepts_empty_payload_schema() {
    let text = r#"{"fields": []}"#;

    let raw: EventRaw = serde_json::from_str(text).unwrap();

    assert!(raw.fields.is_empty());
    assert_eq!(raw.format_version, None);
    assert_eq!(raw.description, None);
}

//-----------------------------------------------------
// Semantic Validation Boundaries
//-----------------------------------------------------

#[test]
fn event_raw_preserves_duplicate_and_invalid_field_names() {
    let text = r#"
    {
        "fields": [
            {"name": "actor", "type": "entity_id"},
            {"name": "actor", "type": "integer"},
            {"name": "invalid name", "type": "text"}
        ]
    }
    "#;

    let raw: EventRaw = serde_json::from_str(text).unwrap();

    assert_eq!(raw.fields.len(), 3);
    assert_eq!(raw.fields[0].name, "actor");
    assert_eq!(raw.fields[1].name, "actor");
    assert_eq!(raw.fields[2].name, "invalid name");
}

//-----------------------------------------------------
// Invalid JSON Structures
//-----------------------------------------------------

#[test]
fn event_raw_rejects_missing_required_fields() {
    let examples = [
        r#"{}"#,
        r#"{"fields": [{"type": "boolean"}]}"#,
        r#"{"fields": [{"name": "active"}]}"#,
    ];

    for text in examples {
        assert!(serde_json::from_str::<EventRaw>(text).is_err());
    }
}

#[test]
fn event_raw_rejects_unknown_value_type() {
    let text = r#"
    {
        "fields": [
            {"name": "actor", "type": "banana"}
        ]
    }
    "#;

    assert!(serde_json::from_str::<EventRaw>(text).is_err());
}

#[test]
fn event_raw_rejects_unknown_event_property() {
    let text = r#"
    {
        "fields": [],
        "unexpected": true
    }
    "#;

    assert!(serde_json::from_str::<EventRaw>(text).is_err());
}

#[test]
fn event_raw_rejects_unknown_schema_field_property() {
    let text = r#"
    {
        "fields": [
            {
                "name": "actor",
                "type": "entity_id",
                "unexpected": true
            }
        ]
    }
    "#;

    assert!(serde_json::from_str::<EventRaw>(text).is_err());
}
