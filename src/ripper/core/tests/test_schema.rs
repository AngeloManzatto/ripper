//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::schema::{
    PayloadSchema, PayloadSchemaError, SchemaField, SchemaFieldError, ValueType,
};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn schema_field_preserves_name_and_type() {
    let field = SchemaField::new("entity", ValueType::EntityId).unwrap();

    assert_eq!(field.name(), "entity");
    assert_eq!(field.value_type(), &ValueType::EntityId);
}

#[test]
fn schema_fields_accept_valid_identifiers() {
    let names = [
        "entity",
        "previous_location",
        "target2",
        "_internal",
        "Location",
    ];

    for name in names {
        let field = SchemaField::new(name, ValueType::Text).unwrap();

        assert_eq!(field.name(), name);
    }
}

#[test]
fn schema_fields_reject_invalid_identifiers() {
    let names = [
        "",
        " ",
        "2target",
        "target position",
        "target-position",
        "target.position",
        " target",
        "target ",
    ];

    for name in names {
        let result = SchemaField::new(name, ValueType::Text);

        assert_eq!(result, Err(SchemaFieldError::InvalidName(name.to_string())));
    }
}

#[test]
fn schema_fields_support_all_value_types() {
    let types = [
        ValueType::Boolean,
        ValueType::Integer,
        ValueType::Text,
        ValueType::EntityId,
        ValueType::LevelId,
        ValueType::Position,
        ValueType::Location,
        ValueType::list(ValueType::Integer),
        ValueType::list(
            ValueType::list(ValueType::Position)
        ),
    ];

    for value_type in types {
        let field = SchemaField::new(
            "value",
            value_type.clone(),
        ).unwrap();

        assert_eq!(field.value_type(), &value_type);
    }
}

#[test]
fn schema_fields_preserve_case_sensitive_names() {
    let first = SchemaField::new("entity", ValueType::EntityId).unwrap();

    let second = SchemaField::new("Entity", ValueType::EntityId).unwrap();

    assert_ne!(first, second);
}

//-----------------------------------------------------
// PayloadSchema Tests
//-----------------------------------------------------

#[test]
fn empty_payload_schema_has_no_fields() {
    let schema = PayloadSchema::new([]).unwrap();

    assert!(schema.is_empty());
    assert_eq!(schema.len(), 0);
    assert_eq!(schema.iter().count(), 0);
    assert_eq!(schema.field_type("entity"), None);
}

#[test]
fn payload_schema_resolves_declared_field_types() {
    let schema = PayloadSchema::new([
        SchemaField::new("entity", ValueType::EntityId).unwrap(),
        SchemaField::new("location", ValueType::Location).unwrap(),
        SchemaField::new("active", ValueType::Boolean).unwrap(),
    ])
    .unwrap();

    assert_eq!(schema.len(), 3);
    assert!(!schema.is_empty());

    assert_eq!(schema.field_type("entity"), Some(&ValueType::EntityId));

    assert_eq!(schema.field_type("location"), Some(&ValueType::Location));

    assert_eq!(schema.field_type("active"), Some(&ValueType::Boolean));

    assert_eq!(schema.field_type("unknown"), None);
}

#[test]
fn payload_schema_rejects_conflicting_field_types() {
    let result = PayloadSchema::new([
        SchemaField::new("value", ValueType::Integer).unwrap(),
        SchemaField::new("value", ValueType::Text).unwrap(),
    ]);

    assert_eq!(
        result,
        Err(PayloadSchemaError::DuplicateField(String::from("value")))
    );
}

#[test]
fn payload_schema_rejects_identical_field_declarations() {
    let field = SchemaField::new("active", ValueType::Boolean).unwrap();

    let result = PayloadSchema::new([field.clone(), field]);

    assert_eq!(
        result,
        Err(PayloadSchemaError::DuplicateField(String::from("active")))
    );
}

#[test]
fn payload_schema_iterates_in_field_name_order() {
    let schema = PayloadSchema::new([
        SchemaField::new("origin", ValueType::Location).unwrap(),
        SchemaField::new("entity", ValueType::EntityId).unwrap(),
        SchemaField::new("destination", ValueType::Location).unwrap(),
    ])
    .unwrap();

    let fields: Vec<_> = schema.iter().collect();

    assert_eq!(
        fields,
        vec![
            ("destination", &ValueType::Location),
            ("entity", &ValueType::EntityId),
            ("origin", &ValueType::Location),
        ]
    );
}

#[test]
fn payload_schema_preserves_case_sensitive_names() {
    let schema = PayloadSchema::new([
        SchemaField::new("entity", ValueType::EntityId).unwrap(),
        SchemaField::new("Entity", ValueType::Text).unwrap(),
    ])
    .unwrap();

    assert_eq!(schema.len(), 2);

    assert_eq!(schema.field_type("entity"), Some(&ValueType::EntityId));

    assert_eq!(schema.field_type("Entity"), Some(&ValueType::Text));
}

//-----------------------------------------------------
// List Types
//-----------------------------------------------------

#[test]
fn value_type_supports_list_element_types() {
    let list = ValueType::list(ValueType::EntityId);

    assert_eq!(
        list.element_type(),
        Some(&ValueType::EntityId)
    );

    assert_eq!(
        ValueType::Integer.element_type(),
        None
    );
}

#[test]
fn value_type_supports_nested_lists() {
    let inner = ValueType::list(ValueType::Position);

    let outer = ValueType::list(inner.clone());

    assert_eq!(
        outer.element_type(),
        Some(&inner)
    );

    assert_eq!(
        outer.element_type().unwrap().element_type(),
        Some(&ValueType::Position)
    );

    assert_ne!(
        outer,
        ValueType::list(ValueType::Position)
    );
}

#[test]
fn payload_schema_preserves_list_declarations() {
    let list_type = ValueType::list(
        ValueType::EntityId
    );

    let field = SchemaField::new(
        "affected_entities",
        list_type.clone(),
    ).unwrap();

    assert_eq!(
        field.value_type(),
        &list_type
    );

    let schema = PayloadSchema::new([
        field,
    ]).unwrap();

    assert_eq!(
        schema.field_type("affected_entities"),
        Some(&list_type)
    );

    assert_eq!(
        schema.iter().next(),
        Some(("affected_entities", &list_type))
    );
}