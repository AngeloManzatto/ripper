//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashSet;

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::content::defs::event::EventDef;
use crate::ripper::content::ids::EventDefId;

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::Position;

use crate::ripper::core::schema::{
    PayloadSchema,
    SchemaField,
};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::{EntityId, LevelId};

use crate::ripper::events::{
    DefinedEvent,
    DomainEvent,
    EntityRelocated,
    NativeEvent,
};

use crate::ripper::payload::Payload;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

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

fn defined_event() -> DefinedEvent {
    let schema = PayloadSchema::new(
        Vec::<SchemaField>::new()
    ).unwrap();

    let registry = Registry::new(RegistryDefs {
        events: vec![
            EventDef::new(
                "base:pulse".to_string(),
                schema,
            ),
        ],

        ..Default::default()
    });

    let def_id: EventDefId = registry
        .id_of("base:pulse")
        .unwrap();

    DefinedEvent::new(
        &registry,
        def_id,
        Payload::default(),
    ).unwrap()
}

//-----------------------------------------------------
// Event Conversion
//-----------------------------------------------------

#[test]
fn native_events_convert_to_domain_events() {
    let relocation = relocation();

    let event = DomainEvent::from(relocation);

    assert_eq!(
        event,
        DomainEvent::Native(
            NativeEvent::EntityRelocated(relocation)
        )
    );
}

#[test]
fn defined_events_convert_to_domain_events() {
    let defined = defined_event();

    let event = DomainEvent::from(defined.clone());

    assert_eq!(
        event,
        DomainEvent::Defined(defined)
    );
}

//-----------------------------------------------------
// Hybrid Event Collections
//-----------------------------------------------------

#[test]
fn native_and_defined_events_can_share_a_collection() {
    let events: Vec<DomainEvent> = vec![
        relocation().into(),
        defined_event().into(),
    ];

    assert_eq!(events.len(), 2);

    assert!(matches!(
        &events[0],
        DomainEvent::Native(
            NativeEvent::EntityRelocated(_)
        )
    ));

    assert!(matches!(
        &events[1],
        DomainEvent::Defined(_)
    ));
}

#[test]
fn domain_events_preserve_hash_and_equality() {
    let native = DomainEvent::from(relocation());
    let defined = DomainEvent::from(defined_event());

    let mut events = HashSet::new();

    assert!(events.insert(native.clone()));
    assert!(!events.insert(native));

    assert!(events.insert(defined.clone()));
    assert!(!events.insert(defined));

    assert_eq!(events.len(), 2);
}