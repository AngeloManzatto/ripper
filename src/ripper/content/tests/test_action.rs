//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::content::defs::action::ActionDef;
use crate::ripper::content::table::Named;

use crate::ripper::core::schema::{
    PayloadSchema, SchemaField, ValueType,
};

//-----------------------------------------------------
// Action Definition
//-----------------------------------------------------

#[test]
fn action_def_preserves_its_qualified_name() {
    let schema = PayloadSchema::new(
        Vec::<SchemaField>::new()
    ).unwrap();

    let action = ActionDef::new(
        "base:wait".to_string(),
        schema,
    );

    assert_eq!(action.name(), "base:wait");
}

#[test]
fn action_def_preserves_its_parameter_schema() {
    let schema = PayloadSchema::new([
        SchemaField::new(
            "target",
            ValueType::EntityId,
        ).unwrap(),

        SchemaField::new(
            "amount",
            ValueType::Integer,
        ).unwrap(),
    ]).unwrap();

    let action = ActionDef::new(
        "base:transfer".to_string(),
        schema.clone(),
    );

    assert_eq!(action.schema(), &schema);
    assert_eq!(action.schema().len(), 2);

    assert_eq!(
        action.schema().field_type("target"),
        Some(&ValueType::EntityId)
    );

    assert_eq!(
        action.schema().field_type("amount"),
        Some(&ValueType::Integer)
    );
}

#[test]
fn action_def_accepts_an_empty_parameter_schema() {
    let schema = PayloadSchema::new(
        Vec::<SchemaField>::new()
    ).unwrap();

    let action = ActionDef::new(
        "base:wait".to_string(),
        schema,
    );

    assert!(action.schema().is_empty());
}

#[test]
fn action_def_shares_its_schema_allocation() {
    let schema = PayloadSchema::new(
        Vec::<SchemaField>::new()
    ).unwrap();

    let def = ActionDef::new(
        "base:wait".to_string(),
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