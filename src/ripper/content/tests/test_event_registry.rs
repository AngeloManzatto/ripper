//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::defs::event::EventDef;
use crate::ripper::content::ids::EventDefId;
use crate::ripper::content::sprite::SpriteCell;
use crate::ripper::content::table::Named;
use crate::ripper::content::{Registry, RegistryDefs};

use crate::ripper::core::grid::Grid;
use crate::ripper::core::schema::{PayloadSchema, SchemaField, ValueType};

//-----------------------------------------------------
// Test helper
//-----------------------------------------------------

fn event_definition(name: &str) -> EventDef {
    let schema =
        PayloadSchema::new([SchemaField::new("entity", ValueType::EntityId).unwrap()]).unwrap();

    EventDef::new(name.to_string(), schema)
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn registry_resolves_event_definitions() {
    let registry = Registry::new(RegistryDefs {
        events: vec![
            event_definition("test:activated"),
            event_definition("test:deactivated"),
        ],
        ..Default::default()
    });

    let first: EventDefId = registry.id_of::<EventDef>("test:activated").unwrap();

    let second: EventDefId = registry.id_of::<EventDef>("test:deactivated").unwrap();

    assert_ne!(first, second);

    let definition = registry.get(first);

    assert_eq!(definition.name(), "test:activated");

    assert_eq!(
        definition.schema().field_type("entity"),
        Some(&ValueType::EntityId)
    );

    assert_eq!(registry.get(second).name(), "test:deactivated");
}

#[test]
fn registry_handles_unknown_event_definitions() {
    let registry = Registry::new(RegistryDefs::default());

    assert!(registry.table::<EventDef>().is_empty());

    assert_eq!(registry.id_of::<EventDef>("test:unknown"), None);

    assert!(registry.try_get(EventDefId::new(0)).is_none());
}

#[test]
#[should_panic]
fn registry_rejects_duplicate_event_definitions() {
    Registry::new(RegistryDefs {
        events: vec![
            event_definition("test:activated"),
            event_definition("test:activated"),
        ],
        ..Default::default()
    });
}

#[test]
fn registry_keeps_event_and_entity_definitions_independent() {
    let name = "test:shared";

    let registry = Registry::new(RegistryDefs {
        entities: vec![EntityDef::new(
            name.to_string(),
            1,
            Grid::new(1, 1, SpriteCell::default()),
            Grid::new(1, 1, true),
        )],

        events: vec![event_definition(name)],

        ..Default::default()
    });

    let entity_id = registry.id_of::<EntityDef>(name).unwrap();

    let event_id = registry.id_of::<EventDef>(name).unwrap();

    assert_eq!(registry.get(entity_id).name(), name);
    assert_eq!(registry.get(event_id).name(), name);

    assert_eq!(registry.table::<EntityDef>().len(), 1);
    assert_eq!(registry.table::<EventDef>().len(), 1);
}
