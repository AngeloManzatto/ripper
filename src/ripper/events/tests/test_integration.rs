//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::fs;

use crate::ripper::content::Registry;
use crate::ripper::content::ids::EventDefId;

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::Position;
use crate::ripper::core::schema::ValueType;

use crate::ripper::loader::load_registry::load_registry;

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::{EntityId, LevelId};

use crate::ripper::events::{
    DefinedEvent,
    DefinedEventError,
    DomainEvent,
    EntityRelocated,
    NativeEvent,
};

use crate::ripper::payload::{
    Payload,
    PayloadValidationError,
    RuntimeList,
    RuntimeValue,
};

//-----------------------------------------------------
// Fixtures
//-----------------------------------------------------

const ZONE_ENTERED: &str = r#"
{
    "format_version": 1,
    "fields": [
        {
            "name": "actor",
            "type": "entity_id"
        },
        {
            "name": "location",
            "type": "location"
        },
        {
            "name": "affected_entities",
            "type": {"list": "entity_id"}
        }
    ]
}
"#;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn event_registry(test_name: &str) -> Registry {
    let root = std::env::temp_dir().join(
        format!(
            "ripper_events_{}_{}",
            std::process::id(),
            test_name
        )
    );

    let _ = fs::remove_dir_all(&root);

    let base = root.join("base");
    let events = base.join("event/mechanisms");

    fs::create_dir_all(&events).unwrap();

    fs::write(
        base.join("pack.json"),
        r#"{"version":"0.1.0"}"#,
    ).unwrap();

    fs::write(
        events.join("zone_entered.json"),
        ZONE_ENTERED,
    ).unwrap();

    let result = load_registry(&root);

    fs::remove_dir_all(&root).unwrap();

    result.unwrap()
}

fn relocation() -> EntityRelocated {
    let mut authority = NamespaceAuthority::new();

    let entity_namespace =
        authority.allocate().unwrap().id();

    let level_namespace =
        authority.allocate().unwrap().id();

    let entity_id = EntityId::new(
        entity_namespace,
        0,
    );

    let level_id = LevelId::new(
        level_namespace,
        0,
    );

    EntityRelocated::new(
        entity_id,
        Location::new(
            level_id,
            Position::new(1, 1),
        ),
        Location::new(
            level_id,
            Position::new(1, 2),
        ),
    ).unwrap()
}

fn zone_payload(
    relocation: &EntityRelocated,
) -> Payload {
    let affected = RuntimeList::new(
        ValueType::EntityId,
        vec![
            RuntimeValue::EntityId(
                relocation.entity_id()
            ),
        ],
    ).unwrap();

    Payload::new([
        (
            "actor",
            RuntimeValue::EntityId(
                relocation.entity_id()
            ),
        ),
        (
            "location",
            RuntimeValue::Location(
                relocation.destination()
            ),
        ),
        (
            "affected_entities",
            RuntimeValue::List(affected),
        ),
    ]).unwrap()
}

//-----------------------------------------------------
// End-to-End Integration
//-----------------------------------------------------

#[test]
fn loaded_event_definitions_produce_domain_events() {
    let registry = event_registry("loaded_event");

    let def_id: EventDefId = registry
        .id_of("base:mechanisms/zone_entered")
        .unwrap();

    let relocated = relocation();

    let defined = DefinedEvent::new(
        &registry,
        def_id,
        zone_payload(&relocated),
    ).unwrap();

    let events: Vec<DomainEvent> = vec![
        relocated.into(),
        defined.into(),
    ];

    assert_eq!(events.len(), 2);

    assert_eq!(
        events[0],
        DomainEvent::Native(
            NativeEvent::EntityRelocated(relocated)
        )
    );

    let DomainEvent::Defined(event) = &events[1] else {
        panic!("expected a data-defined event");
    };

    assert_eq!(event.def_id(), def_id);

    assert_eq!(
        event.payload().get("actor"),
        Some(&RuntimeValue::EntityId(
            relocated.entity_id()
        ))
    );

    assert_eq!(
        event.payload().get("location"),
        Some(&RuntimeValue::Location(
            relocated.destination()
        ))
    );

    let Some(RuntimeValue::List(list)) =
        event.payload().get("affected_entities")
    else {
        panic!("expected an entity list");
    };

    assert_eq!(list.element_type(), &ValueType::EntityId);
    assert_eq!(list.len(), 1);
}

//-----------------------------------------------------
// Runtime Validation
//-----------------------------------------------------

#[test]
fn loaded_event_rejects_an_incompatible_runtime_list() {
    let registry = event_registry("invalid_list");

    let def_id: EventDefId = registry
        .id_of("base:mechanisms/zone_entered")
        .unwrap();

    let relocated = relocation();

    let wrong_list = RuntimeList::new(
        ValueType::Boolean,
        vec![],
    ).unwrap();

    let payload = Payload::new([
        (
            "actor",
            RuntimeValue::EntityId(
                relocated.entity_id()
            ),
        ),
        (
            "location",
            RuntimeValue::Location(
                relocated.destination()
            ),
        ),
        (
            "affected_entities",
            RuntimeValue::List(wrong_list),
        ),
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
                    field: "affected_entities".to_string(),

                    expected: ValueType::list(
                        ValueType::EntityId
                    ),

                    actual: ValueType::list(
                        ValueType::Boolean
                    ),
                },
            ],
        })
    );
}

//-----------------------------------------------------
// Schema Lifetime
//-----------------------------------------------------

#[test]
fn repeated_events_share_and_retain_their_schema() {
    let registry = event_registry("schema_lifetime");

    let def_id: EventDefId = registry
        .id_of("base:mechanisms/zone_entered")
        .unwrap();

    let relocated = relocation();

    let first = DefinedEvent::new(
        &registry,
        def_id,
        zone_payload(&relocated),
    ).unwrap();

    let second = DefinedEvent::new(
        &registry,
        def_id,
        zone_payload(&relocated),
    ).unwrap();

    assert!(std::ptr::eq(
        first.validated_payload().schema(),
        registry.get(def_id).schema()
    ));

    // Release the registry.
    drop(registry);

    // Both events still own their shared schema.
    assert!(std::ptr::eq(
        first.validated_payload().schema(),
        second.validated_payload().schema()
    ));

    assert_eq!(
        first.validated_payload()
            .schema()
            .field_type("affected_entities"),
        Some(&ValueType::list(ValueType::EntityId))
    );

    assert_eq!(first, second);

    // Equal event data must not prevent us from retaining
    // separate occurrences.
    let events: Vec<DomainEvent> = vec![
        first.into(),
        second.into(),
    ];

    assert_eq!(events.len(), 2);
}