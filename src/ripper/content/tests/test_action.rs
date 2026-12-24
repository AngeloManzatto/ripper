//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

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