//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::fs;

use crate::ripper::actions::{
    ActionBinding,
    ActionCode,
    ActionIntent,
    ActionRequest,
    ActionRequestBuffer,
    ActionVocabulary,
    ActionResolutionError,
    ActionPreparationError,
    DefinedActionError,
    NativeAction,
    PreparedOperation,
    resolve_action,
    prepare_action,
};

use crate::ripper::content::Registry;
use crate::ripper::content::defs::action::ActionDef;

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::schema::ValueType;

use crate::ripper::loader::load_registry::load_registry;

use crate::ripper::payload::{
    Payload,
    RuntimeValue,
    RuntimeList,
    PayloadValidationError,
};

use crate::ripper::world::ids::EntityId;

//-----------------------------------------------------
// Test definition
//-----------------------------------------------------

const TRANSFER_ACTION: &str = r#"
{
    "format_version": 1,
    "fields": [
        {"name": "amount", "type": "integer"},
        {"name": "targets", "type": {"list": "entity_id"}}
    ]
}
"#;

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

/// Loads an action definition through a real content pack.
fn test_registry(name: &str) -> Registry {
    let root = std::env::temp_dir().join(format!(
        "ripper_action_integration_{}_{}",
        std::process::id(),
        name
    ));

    let _ = fs::remove_dir_all(&root);

    let base = root.join("base");
    let actions = base.join("action");

    fs::create_dir_all(&actions).unwrap();

    fs::write(
        base.join("pack.json"),
        r#"{"version":"0.1.0"}"#,
    )
    .unwrap();

    fs::write(
        actions.join("transfer.json"),
        TRANSFER_ACTION,
    )
    .unwrap();

    let result = load_registry(&root);

    fs::remove_dir_all(&root).unwrap();

    result.unwrap()
}

/// Creates independent runtime identities for testing.
///
/// These identifiers do not require an instantiated World,
/// since action preparation does not evaluate entity liveness.
fn test_entities() -> [EntityId; 3] {
    let mut authority = NamespaceAuthority::new();

    let namespace = authority.allocate().unwrap().id();

    [
        EntityId::new(namespace, 0),
        EntityId::new(namespace, 1),
        EntityId::new(namespace, 2),
    ]
}

/// Creates parameters for the transfer action.
fn transfer_parameters(
    element_type: ValueType,
    targets: Vec<RuntimeValue>,
) -> Payload {
    let targets = RuntimeList::new(
        element_type,
        targets,
    )
    .unwrap();

    Payload::new([
        ("amount", RuntimeValue::Integer(42)),
        ("targets", RuntimeValue::List(targets)),
    ])
    .unwrap()
}

//-----------------------------------------------------
// End-to-end integration
//-----------------------------------------------------

#[test]
fn loaded_action_prepares_through_complete_pipeline() {
    let registry = test_registry("complete");

    let [actor, target_a, target_b] = test_entities();

    let def_id = registry
        .id_of::<ActionDef>("base:transfer")
        .unwrap();

    let code = ActionCode::new(17);

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            code,
            ActionIntent::Invoke { def_id },
        ),
    ])
    .unwrap();

    let parameters = transfer_parameters(
        ValueType::EntityId,
        vec![
            RuntimeValue::EntityId(target_a),
            RuntimeValue::EntityId(target_b),
        ],
    );

    let request = ActionRequest::with_parameters(
        actor,
        code,
        parameters.clone(),
    );

    let mut buffer = ActionRequestBuffer::new();

    buffer.push(request);

    let mut prepared: Vec<_> = buffer
        .take_all()
        .into_iter()
        .map(|request| {
            let resolved =
                resolve_action(&vocabulary, request).unwrap();

            prepare_action(&registry, resolved).unwrap()
        })
        .collect();

    assert!(buffer.is_empty());
    assert_eq!(prepared.len(), 1);

    let prepared = prepared.pop().unwrap();

    assert_eq!(prepared.actor(), actor);
    assert_eq!(prepared.code(), code);

    let PreparedOperation::Defined(action) =
        prepared.operation()
    else {
        panic!("expected a defined action");
    };

    assert_eq!(action.def_id(), def_id);
    assert_eq!(action.parameters(), &parameters);

    // The runtime action shares the definition's schema.
    assert!(std::ptr::eq(
        action.validated_parameters().schema(),
        registry.get(def_id).schema(),
    ));
}

#[test]
fn mixed_action_batch_preserves_individual_results() {
    let registry = test_registry("mixed");

    let [actor, target, _] = test_entities();

    let def_id = registry
        .id_of::<ActionDef>("base:transfer")
        .unwrap();

    let wait_code = ActionCode::new(0);
    let transfer_code = ActionCode::new(17);

    let invoke = ActionIntent::Invoke { def_id };

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            wait_code,
            ActionIntent::Wait,
        ),
        ActionBinding::new(
            transfer_code,
            invoke,
        ),
    ])
    .unwrap();

    let wait = ActionRequest::new(actor, wait_code);

    let invalid = ActionRequest::with_parameters(
        actor,
        transfer_code,
        transfer_parameters(
            ValueType::Boolean,
            vec![],
        ),
    );

    let unbound = ActionRequest::new(
        actor,
        ActionCode::new(99),
    );

    let valid = ActionRequest::with_parameters(
        actor,
        transfer_code,
        transfer_parameters(
            ValueType::EntityId,
            vec![RuntimeValue::EntityId(target)],
        ),
    );

    let mut buffer = ActionRequestBuffer::new();

    buffer.push(wait);
    buffer.push(invalid.clone());
    buffer.push(unbound.clone());
    buffer.push(valid.clone());

    let mut results = buffer
        .take_all()
        .into_iter()
        .map(|request| {
            resolve_action(&vocabulary, request)
                .map(|resolved| {
                    prepare_action(&registry, resolved)
                })
        });

    // Native action succeeds.
    let first = results.next().unwrap().unwrap().unwrap();

    assert_eq!(
        first.operation(),
        &PreparedOperation::Native(NativeAction::Wait)
    );

    // Defined action fails parameter validation.
    let failure = results.next().unwrap().unwrap().unwrap_err();

    assert_eq!(failure.request, invalid);
    assert_eq!(failure.intent, invoke);

    assert_eq!(
        failure.error,
        ActionPreparationError::DefinedAction(
            DefinedActionError::InvalidParameters {
                def_id,
                errors: vec![
                    PayloadValidationError::TypeMismatch {
                        field: String::from("targets"),
                        expected: ValueType::list(
                            ValueType::EntityId,
                        ),
                        actual: ValueType::list(
                            ValueType::Boolean,
                        ),
                    },
                ],
            }
        )
    );

    // Unbound code fails during resolution.
    let resolution_error =
        results.next().unwrap().unwrap_err();

    assert_eq!(
        resolution_error,
        ActionResolutionError::UnboundCode {
            request: unbound,
        }
    );

    // A subsequent valid action still succeeds.
    let last = results.next().unwrap().unwrap().unwrap();

    let PreparedOperation::Defined(action) =
        last.operation()
    else {
        panic!("expected a defined action");
    };

    assert_eq!(last.actor(), actor);
    assert_eq!(last.code(), transfer_code);
    assert_eq!(action.def_id(), def_id);
    assert_eq!(action.parameters(), valid.parameters());

    assert!(results.next().is_none());
    assert!(buffer.is_empty());
}

