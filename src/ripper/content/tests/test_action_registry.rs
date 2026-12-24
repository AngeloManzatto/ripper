//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::{Registry, RegistryDefs};

use crate::ripper::content::defs::action::ActionDef;
use crate::ripper::content::defs::event::EventDef;

use crate::ripper::content::ids::{
    ActionDefId, EventDefId,
};

use crate::ripper::content::table::Named;

use crate::ripper::core::schema::{
    PayloadSchema, SchemaField, ValueType,
};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn action(name: &str) -> ActionDef {
    let schema = PayloadSchema::new([
        SchemaField::new(
            "target",
            ValueType::EntityId,
        ).unwrap(),
    ]).unwrap();

    ActionDef::new(name.to_string(), schema)
}

//-----------------------------------------------------
// Action Registry
//-----------------------------------------------------

#[test]
fn an_action_definition_is_findable_by_name_and_id() {
    let registry = Registry::new(RegistryDefs {
        actions: vec![action("base:open")],
        ..Default::default()
    });

    assert_eq!(registry.table::<ActionDef>().len(), 1);

    let id: ActionDefId = registry
        .id_of("base:open")
        .unwrap();

    let def = registry.get(id);

    assert_eq!(def.name(), "base:open");

    assert_eq!(
        def.schema().field_type("target"),
        Some(&ValueType::EntityId)
    );
}

#[test]
fn an_empty_action_registry_has_no_definitions() {
    let registry = Registry::new(
        RegistryDefs::default()
    );

    assert!(registry.table::<ActionDef>().is_empty());

    assert!(
        registry.id_of::<ActionDef>("base:unknown").is_none()
    );
}

#[test]
#[should_panic]
fn duplicate_action_definitions_are_rejected() {
    Registry::new(RegistryDefs {
        actions: vec![
            action("base:open"),
            action("base:open"),
        ],
        ..Default::default()
    });
}

//-----------------------------------------------------
// Content Kind Isolation
//-----------------------------------------------------

#[test]
fn action_and_event_definitions_have_independent_tables() {
    let event_schema = PayloadSchema::new([
        SchemaField::new(
            "active",
            ValueType::Boolean,
        ).unwrap(),
    ]).unwrap();

    let registry = Registry::new(RegistryDefs {
        actions: vec![action("base:signal")],

        events: vec![EventDef::new(
            "base:signal".to_string(),
            event_schema,
        )],

        ..Default::default()
    });

    let action_id: ActionDefId = registry
        .id_of("base:signal")
        .unwrap();

    let event_id: EventDefId = registry
        .id_of("base:signal")
        .unwrap();

    assert_eq!(registry.table::<ActionDef>().len(), 1);
    assert_eq!(registry.table::<EventDef>().len(), 1);

    assert_eq!(
        registry.get(action_id).schema().field_type("target"),
        Some(&ValueType::EntityId)
    );

    assert_eq!(
        registry.get(event_id).schema().field_type("active"),
        Some(&ValueType::Boolean)
    );
}