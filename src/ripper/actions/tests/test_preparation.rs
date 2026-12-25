//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::*;

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::content::defs::action::ActionDef;
use crate::ripper::content::ids::ActionDefId;

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::Offset;

use crate::ripper::core::schema::{
    PayloadSchema,
    SchemaField,
    ValueType,
};

use crate::ripper::world::ids::EntityId;

use crate::ripper::payload::{
    Payload,
    RuntimeValue,
    PayloadValidationError,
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

    Registry::new(RegistryDefs {
        actions: vec![
            ActionDef::new(
                "base:transfer".to_string(),
                schema,
            ),
        ],

        ..Default::default()
    })
}

fn resolve(
    intent: ActionIntent,
    parameters: Payload,
) -> ResolvedAction {
    let mut authority = NamespaceAuthority::new();
    let namespace = authority.allocate().unwrap().id();

    let actor = EntityId::new(namespace, 0);
    let code = ActionCode::new(7);

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(code, intent),
    ]).unwrap();

    resolve_action(
        &vocabulary,
        ActionRequest::with_parameters(
            actor,
            code,
            parameters,
        ),
    ).unwrap()
}

fn amount_parameters() -> Payload {
    Payload::new([
        ("amount", RuntimeValue::Integer(42)),
    ]).unwrap()
}

//-----------------------------------------------------
// Native Actions
//-----------------------------------------------------

#[test]
fn preparation_accepts_native_wait() {
    let registry = registry();

    let resolved = resolve(
        ActionIntent::Wait,
        Payload::default(),
    );

    let actor = resolved.request().actor();
    let code = resolved.request().code();

    let prepared = prepare_action(
        &registry,
        resolved,
    ).unwrap();

    assert_eq!(prepared.actor(), actor);
    assert_eq!(prepared.code(), code);

    assert_eq!(
        prepared.operation(),
        &PreparedOperation::Native(NativeAction::Wait)
    );
}

#[test]
fn preparation_preserves_native_movement_offset() {
    let registry = registry();

    let offset = Offset::new(0, 1);

    let resolved = resolve(
        ActionIntent::Move { offset },
        Payload::default(),
    );

    let prepared = prepare_action(
        &registry,
        resolved,
    ).unwrap();

    assert_eq!(
        prepared.operation(),
        &PreparedOperation::Native(
            NativeAction::Move { offset }
        )
    );
}

//-----------------------------------------------------
// Defined Actions
//-----------------------------------------------------

#[test]
fn preparation_validates_defined_actions() {
    let registry = registry();

    let def_id: ActionDefId = registry
        .id_of("base:transfer")
        .unwrap();

    let resolved = resolve(
        ActionIntent::Invoke { def_id },
        amount_parameters(),
    );

    let prepared = prepare_action(
        &registry,
        resolved,
    ).unwrap();

    let PreparedOperation::Defined(action) =
        prepared.operation()
    else {
        panic!("expected a defined action");
    };

    assert_eq!(action.def_id(), def_id);

    assert_eq!(
        action.parameters().get("amount"),
        Some(&RuntimeValue::Integer(42))
    );
}

//-----------------------------------------------------
// Preparation Failures
//-----------------------------------------------------

#[test]
fn preparation_rejects_unexpected_native_parameters() {
    let registry = registry();

    let intentions = [
        ActionIntent::Wait,

        ActionIntent::Move {
            offset: Offset::new(0, 1),
        },
    ];

    for intent in intentions {
        let resolved = resolve(
            intent,
            amount_parameters(),
        );

        let request = resolved.request().clone();

        let failure = prepare_action(
            &registry,
            resolved,
        ).unwrap_err();

        assert_eq!(failure.request, request);
        assert_eq!(failure.intent, intent);

        assert_eq!(
            failure.error,
            ActionPreparationError::UnexpectedNativeParameters
        );
    }
}

#[test]
fn preparation_preserves_requests_with_unknown_definitions() {
    let registry = registry();

    let def_id = ActionDefId::new(999);

    let intent = ActionIntent::Invoke { def_id };

    let resolved = resolve(
        intent,
        amount_parameters(),
    );

    let request = resolved.request().clone();

    let failure = prepare_action(
        &registry,
        resolved,
    ).unwrap_err();

    assert_eq!(failure.request, request);
    assert_eq!(failure.intent, intent);

    assert_eq!(
        failure.error,
        ActionPreparationError::DefinedAction(
            DefinedActionError::UnknownDefinition {
                def_id,
            }
        )
    );
}

#[test]
fn preparation_preserves_requests_with_invalid_parameters() {
    let registry = registry();

    let def_id: ActionDefId = registry
        .id_of("base:transfer")
        .unwrap();

    let parameters = Payload::new([
        ("amount", RuntimeValue::Boolean(true)),
    ]).unwrap();

    let intent = ActionIntent::Invoke { def_id };

    let resolved = resolve(
        intent,
        parameters,
    );

    let request = resolved.request().clone();

    let failure = prepare_action(
        &registry,
        resolved,
    ).unwrap_err();

    assert_eq!(failure.request, request);
    assert_eq!(failure.intent, intent);

    assert_eq!(
        failure.error,
        ActionPreparationError::DefinedAction(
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
        )
    );
}