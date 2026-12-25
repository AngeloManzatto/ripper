//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::content::defs::action::ActionDef;
use crate::ripper::content::ids::ActionDefId;

use crate::ripper::core::schema::{
    PayloadSchema,
    SchemaField,
    ValueType,
};

use crate::ripper::actions::{
    DefinedAction,
    DefinedActionError,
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
            "amount",
            ValueType::Integer,
        ).unwrap(),
    ]).unwrap();

    let empty_schema = PayloadSchema::new(
        Vec::<SchemaField>::new()
    ).unwrap();

    Registry::new(RegistryDefs {
        actions: vec![
            ActionDef::new(
                "base:transfer".to_string(),
                schema.clone(),
            ),

            ActionDef::new(
                "base:consume".to_string(),
                schema,
            ),

            ActionDef::new(
                "base:signal".to_string(),
                empty_schema,
            ),
        ],

        ..Default::default()
    })
}

fn amount_parameters(amount: i64) -> Payload {
    Payload::new([
        ("amount", RuntimeValue::Integer(amount)),
    ]).unwrap()
}

//-----------------------------------------------------
// Action Construction
//-----------------------------------------------------

#[test]
fn defined_action_preserves_identity_and_parameters() {
    let registry = registry();

    let def_id: ActionDefId = registry
        .id_of("base:transfer")
        .unwrap();

    let action = DefinedAction::new(
        &registry,
        def_id,
        amount_parameters(42),
    ).unwrap();

    assert_eq!(action.def_id(), def_id);

    assert_eq!(
        action.parameters().get("amount"),
        Some(&RuntimeValue::Integer(42))
    );

    assert!(std::ptr::eq(
        action.validated_parameters().schema(),
        registry.get(def_id).schema()
    ));
}

#[test]
fn defined_action_supports_empty_parameters() {
    let registry = registry();

    let def_id: ActionDefId = registry
        .id_of("base:signal")
        .unwrap();

    let action = DefinedAction::new(
        &registry,
        def_id,
        Payload::default(),
    ).unwrap();

    assert!(action.parameters().is_empty());
}

//-----------------------------------------------------
// Invalid Actions
//-----------------------------------------------------

#[test]
fn defined_action_rejects_unknown_definition() {
    let registry = registry();
    let def_id = ActionDefId::new(999);

    let result = DefinedAction::new(
        &registry,
        def_id,
        Payload::default(),
    );

    assert_eq!(
        result,
        Err(DefinedActionError::UnknownDefinition {
            def_id,
        })
    );
}

#[test]
fn defined_action_rejects_incompatible_parameters() {
    let registry = registry();

    let def_id: ActionDefId = registry
        .id_of("base:transfer")
        .unwrap();

    let parameters = Payload::new([
        ("amount", RuntimeValue::Boolean(true)),
    ]).unwrap();

    let result = DefinedAction::new(
        &registry,
        def_id,
        parameters,
    );

    assert_eq!(
        result,
        Err(DefinedActionError::InvalidParameters {
            def_id,
            errors: vec![
                PayloadValidationError::TypeMismatch {
                    field: "amount".to_string(),
                    expected: ValueType::Integer,
                    actual: ValueType::Boolean,
                },
            ],
        })
    );
}

//-----------------------------------------------------
// Semantic Identity
//-----------------------------------------------------

#[test]
fn different_action_definitions_remain_distinct() {
    let registry = registry();

    let first_id: ActionDefId = registry
        .id_of("base:transfer")
        .unwrap();

    let second_id: ActionDefId = registry
        .id_of("base:consume")
        .unwrap();

    let first = DefinedAction::new(
        &registry,
        first_id,
        amount_parameters(42),
    ).unwrap();

    let second = DefinedAction::new(
        &registry,
        second_id,
        amount_parameters(42),
    ).unwrap();

    assert_eq!(
        first.parameters(),
        second.parameters()
    );

    assert_ne!(first.def_id(), second.def_id());
    assert_ne!(first, second);
}

#[test]
fn recoverable_action_preserves_parameters_for_unknown_definition() {
    let registry = registry();
    let def_id = ActionDefId::new(999);

    let parameters = amount_parameters(42);

    let failure = DefinedAction::new_recoverable(
        &registry,
        def_id,
        parameters.clone(),
    ).unwrap_err();

    assert_eq!(failure.parameters, parameters);

    assert_eq!(
        failure.error,
        DefinedActionError::UnknownDefinition {
            def_id,
        }
    );
}

#[test]
fn recoverable_action_preserves_invalid_parameters() {
    let registry = registry();

    let def_id: ActionDefId = registry
        .id_of("base:transfer")
        .unwrap();

    let parameters = Payload::new([
        ("amount", RuntimeValue::Boolean(true)),
    ]).unwrap();

    let failure = DefinedAction::new_recoverable(
        &registry,
        def_id,
        parameters.clone(),
    ).unwrap_err();

    assert_eq!(failure.parameters, parameters);

    assert_eq!(
        failure.error,
        DefinedActionError::InvalidParameters {
            def_id,
            errors: vec![
                PayloadValidationError::TypeMismatch {
                    field: "amount".to_string(),
                    expected: ValueType::Integer,
                    actual: ValueType::Boolean,
                },
            ],
        }
    );
}