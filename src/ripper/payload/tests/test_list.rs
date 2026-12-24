//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::schema::ValueType;

use crate::ripper::payload::{
    Payload,
    RuntimeList,
    RuntimeListError,
    RuntimeValue,
};

//-----------------------------------------------------
// List Construction
//-----------------------------------------------------

#[test]
fn runtime_list_preserves_values_and_order() {
    let values = vec![
        RuntimeValue::Integer(10),
        RuntimeValue::Integer(20),
        RuntimeValue::Integer(10),
    ];

    let list = RuntimeList::new(
        ValueType::Integer,
        values.clone(),
    ).unwrap();

    assert_eq!(list.len(), 3);
    assert!(!list.is_empty());
    assert_eq!(list.as_slice(), values.as_slice());

    assert_eq!(
        list.get(1),
        Some(&RuntimeValue::Integer(20))
    );

    assert_eq!(list.get(3), None);
}

#[test]
fn runtime_list_rejects_incompatible_elements() {
    let result = RuntimeList::new(
        ValueType::Integer,
        vec![
            RuntimeValue::Integer(10),
            RuntimeValue::Boolean(true),
        ],
    );

    assert_eq!(
        result,
        Err(RuntimeListError::TypeMismatch {
            index: 1,
            expected: ValueType::Integer,
            actual: ValueType::Boolean,
        })
    );
}

#[test]
fn empty_runtime_lists_preserve_their_element_types() {
    let integers = RuntimeList::new(
        ValueType::Integer,
        vec![],
    ).unwrap();

    let booleans = RuntimeList::new(
        ValueType::Boolean,
        vec![],
    ).unwrap();

    assert!(integers.is_empty());
    assert!(booleans.is_empty());

    assert_eq!(
        integers.element_type(),
        &ValueType::Integer
    );

    assert_ne!(integers, booleans);
}

//-----------------------------------------------------
// Type Compatibility
//-----------------------------------------------------

#[test]
fn runtime_list_reports_its_complete_value_type() {
    let list = RuntimeList::new(
        ValueType::Integer,
        vec![RuntimeValue::Integer(42)],
    ).unwrap();

    let value = RuntimeValue::List(list);

    let expected = ValueType::list(ValueType::Integer);

    assert_eq!(value.value_type(), expected);

    assert!(value.matches_type(&expected));

    assert!(!value.matches_type(
        &ValueType::list(ValueType::Boolean)
    ));

    assert!(!value.matches_type(&ValueType::Integer));
}

#[test]
fn primitive_values_support_type_matching() {
    let value = RuntimeValue::Integer(42);

    assert!(value.matches_type(&ValueType::Integer));
    assert!(!value.matches_type(&ValueType::Boolean));

    assert!(!value.matches_type(
        &ValueType::list(ValueType::Integer)
    ));
}

//-----------------------------------------------------
// Nested Lists
//-----------------------------------------------------

#[test]
fn runtime_list_supports_nested_lists() {
    let first = RuntimeList::new(
        ValueType::Integer,
        vec![
            RuntimeValue::Integer(1),
            RuntimeValue::Integer(2),
        ],
    ).unwrap();

    let second = RuntimeList::new(
        ValueType::Integer,
        vec![],
    ).unwrap();

    let outer = RuntimeList::new(
        ValueType::list(ValueType::Integer),
        vec![
            RuntimeValue::List(first),
            RuntimeValue::List(second),
        ],
    ).unwrap();

    assert_eq!(outer.len(), 2);

    assert_eq!(
        outer.value_type(),
        ValueType::list(
            ValueType::list(ValueType::Integer)
        )
    );
}

#[test]
fn runtime_list_rejects_incompatible_nested_lists() {
    let inner = RuntimeList::new(
        ValueType::Boolean,
        vec![],
    ).unwrap();

    let result = RuntimeList::new(
        ValueType::list(ValueType::Integer),
        vec![RuntimeValue::List(inner)],
    );

    assert_eq!(
        result,
        Err(RuntimeListError::TypeMismatch {
            index: 0,
            expected: ValueType::list(
                ValueType::Integer
            ),
            actual: ValueType::list(
                ValueType::Boolean
            ),
        })
    );
}

//-----------------------------------------------------
// Payload Integration
//-----------------------------------------------------

#[test]
fn payload_can_contain_a_runtime_list() {
    let list = RuntimeList::new(
        ValueType::Integer,
        vec![
            RuntimeValue::Integer(10),
            RuntimeValue::Integer(20),
        ],
    ).unwrap();

    let payload = Payload::new([
        ("observations", RuntimeValue::List(list.clone())),
    ]).unwrap();

    assert_eq!(
        payload.get("observations"),
        Some(&RuntimeValue::List(list))
    );
}