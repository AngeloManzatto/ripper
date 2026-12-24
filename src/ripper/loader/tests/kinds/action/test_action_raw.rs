//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::loader::kinds::action::raw::ActionRaw;
use crate::ripper::loader::schema::ValueTypeRaw;

//-----------------------------------------------------
// Deserialization
//-----------------------------------------------------

#[test]
fn action_raw_deserializes_parameter_declarations() {
    let text = r#"
    {
        "format_version": 1,
        "description": "Transfer an amount",
        "fields": [
            {"name": "target", "type": "entity_id"},
            {"name": "amount", "type": "integer"}
        ]
    }
    "#;

    let raw: ActionRaw = serde_json::from_str(text).unwrap();

    assert_eq!(raw.format_version, Some(1));

    assert_eq!(
        raw.description.as_deref(),
        Some("Transfer an amount")
    );

    assert_eq!(raw.fields.len(), 2);

    assert_eq!(raw.fields[0].name, "target");

    assert_eq!(
        raw.fields[0].value_type,
        ValueTypeRaw::EntityId
    );

    assert_eq!(raw.fields[1].name, "amount");

    assert_eq!(
        raw.fields[1].value_type,
        ValueTypeRaw::Integer
    );
}

#[test]
fn action_raw_accepts_an_empty_parameter_schema() {
    let raw: ActionRaw = serde_json::from_str(
        r#"{"fields": []}"#
    ).unwrap();

    assert!(raw.fields.is_empty());
    assert_eq!(raw.format_version, None);
    assert_eq!(raw.description, None);
}

//-----------------------------------------------------
// Invalid Definitions
//-----------------------------------------------------

#[test]
fn action_raw_rejects_missing_parameter_schema() {
    assert!(
        serde_json::from_str::<ActionRaw>(r#"{}"#).is_err()
    );
}

#[test]
fn action_raw_rejects_unknown_properties() {
    let text = r#"
    {
        "fields": [],
        "unexpected": true
    }
    "#;

    assert!(serde_json::from_str::<ActionRaw>(text).is_err());
}

#[test]
fn action_raw_rejects_unknown_parameter_types() {
    let text = r#"
    {
        "fields": [
            {"name": "target", "type": "unknown"}
        ]
    }
    "#;

    assert!(serde_json::from_str::<ActionRaw>(text).is_err());
}