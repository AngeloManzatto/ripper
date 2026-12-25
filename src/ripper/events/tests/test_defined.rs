//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::content::defs::event::EventDef;
use crate::ripper::content::ids::EventDefId;

use crate::ripper::core::schema::{
    PayloadSchema,
    SchemaField,
    ValueType,
};

use crate::ripper::events::{
    DefinedEvent,
    DefinedEventError,
};

use crate::ripper::payload::{
    Payload,
    PayloadValidationError,
    RuntimeValue,
};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn registry() -> Registry {
    let schema = PayloadSchema::new([
        SchemaField::new(
            "active",
            ValueType::Boolean,
        ).unwrap(),
    ]).unwrap();

    let empty_schema = PayloadSchema::new(
        Vec::<SchemaField>::new()
    ).unwrap();

    Registry::new(RegistryDefs {
        events: vec![
            EventDef::new(
                "base:activated".to_string(),
                schema.clone(),
            ),

            EventDef::new(
                "base:deactivated".to_string(),
                schema,
            ),

            EventDef::new(
                "base:pulse".to_string(),
                empty_schema,
            ),
        ],

        ..Default::default()
    })
}

fn active_payload(active: bool) -> Payload {
    Payload::new([
        ("active", RuntimeValue::Boolean(active)),
    ]).unwrap()
}

//-----------------------------------------------------
// Event Construction
//-----------------------------------------------------

#[test]
fn defined_event_preserves_identity_and_payload() {
    let registry = registry();

    let def_id: EventDefId = registry
        .id_of("base:activated")
        .unwrap();

    let event = DefinedEvent::new(
        &registry,
        def_id,
        active_payload(true),
    ).unwrap();

    assert_eq!(event.def_id(), def_id);

    assert_eq!(
        event.payload().get("active"),
        Some(&RuntimeValue::Boolean(true))
    );

    assert!(std::ptr::eq(
        event.validated_payload().schema(),
        registry.get(def_id).schema()
    ));
}

#[test]
fn defined_event_supports_empty_payloads() {
    let registry = registry();

    let def_id: EventDefId = registry
        .id_of("base:pulse")
        .unwrap();

    let event = DefinedEvent::new(
        &registry,
        def_id,
        Payload::default(),
    ).unwrap();

    assert!(event.payload().is_empty());
}

//-----------------------------------------------------
// Invalid Events
//-----------------------------------------------------

#[test]
fn defined_event_rejects_unknown_definition() {
    let registry = registry();
    let def_id = EventDefId::new(999);

    let result = DefinedEvent::new(
        &registry,
        def_id,
        Payload::default(),
    );

    assert_eq!(
        result,
        Err(DefinedEventError::UnknownDefinition {
            def_id,
        })
    );
}

#[test]
fn defined_event_rejects_incompatible_payload() {
    let registry = registry();

    let def_id: EventDefId = registry
        .id_of("base:activated")
        .unwrap();

    let payload = Payload::new([
        ("active", RuntimeValue::Integer(42)),
    ]).unwrap();

    let result = DefinedEvent::new(
        &registry,
        def_id,
        payload,
    );

    assert_eq!(
        result,
        Err(DefinedEventError::InvalidPayload {
            def_id,

            errors: vec![
                PayloadValidationError::TypeMismatch {
                    field: "active".to_string(),
                    expected: ValueType::Boolean,
                    actual: ValueType::Integer,
                },
            ],
        })
    );
}

//-----------------------------------------------------
// Semantic Identity
//-----------------------------------------------------

#[test]
fn different_definitions_remain_distinct_events() {
    let registry = registry();

    let first_id: EventDefId = registry
        .id_of("base:activated")
        .unwrap();

    let second_id: EventDefId = registry
        .id_of("base:deactivated")
        .unwrap();

    let first = DefinedEvent::new(
        &registry,
        first_id,
        active_payload(true),
    ).unwrap();

    let second = DefinedEvent::new(
        &registry,
        second_id,
        active_payload(true),
    ).unwrap();

    assert_eq!(first.payload(), second.payload());

    assert_eq!(
        first.validated_payload().schema(),
        second.validated_payload().schema()
    );

    assert_ne!(first.def_id(), second.def_id());
    assert_ne!(first, second);
}