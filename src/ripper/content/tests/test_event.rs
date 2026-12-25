//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::content::defs::event::EventDef;
use crate::ripper::content::table::Named;

use crate::ripper::core::schema::{PayloadSchema, SchemaField, ValueType};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn event_definition_preserves_content_name() {
    let schema = PayloadSchema::new([]).unwrap();

    let definition = EventDef::new(String::from("dungeon:mechanism_activated"), schema);

    assert_eq!(definition.name(), "dungeon:mechanism_activated");
}

#[test]
fn event_definition_preserves_payload_schema() {
    let schema = PayloadSchema::new([
        SchemaField::new("mechanism", ValueType::EntityId).unwrap(),
        SchemaField::new("active", ValueType::Boolean).unwrap(),
    ])
    .unwrap();

    let definition = EventDef::new(String::from("dungeon:mechanism_activated"), schema.clone());

    assert_eq!(definition.schema(), &schema);

    assert_eq!(
        definition.schema().field_type("mechanism"),
        Some(&ValueType::EntityId)
    );

    assert_eq!(
        definition.schema().field_type("active"),
        Some(&ValueType::Boolean)
    );
}

#[test]
fn event_definition_accepts_empty_payload_schema() {
    let schema = PayloadSchema::new([]).unwrap();

    let definition = EventDef::new(String::from("dungeon:ritual_completed"), schema);

    assert!(definition.schema().is_empty());
}

#[test]
fn event_def_shares_its_schema_allocation() {
    let schema = PayloadSchema::new(
        Vec::<SchemaField>::new()
    ).unwrap();

    let def = EventDef::new(
        "base:activated".to_string(),
        schema,
    );

    let first = def.schema_handle();
    let second = def.schema_handle();

    assert!(Arc::ptr_eq(&first, &second));

    assert!(std::ptr::eq(
        def.schema(),
        first.as_ref()
    ));

    let cloned = def.clone();
    let cloned_handle = cloned.schema_handle();

    assert!(Arc::ptr_eq(&first, &cloned_handle));
}