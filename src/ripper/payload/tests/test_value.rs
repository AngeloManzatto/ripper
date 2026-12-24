//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::schema::ValueType;
use crate::ripper::core::position::Position;
use crate::ripper::payload::RuntimeValue;

use crate::ripper::world::ids::{EntityId, LevelId};
use crate::ripper::world::components::location::Location;


//-----------------------------------------------------
// Primitive Values
//-----------------------------------------------------

#[test]
fn primitive_values_report_their_schema_types() {
    assert_eq!(
        RuntimeValue::Boolean(true).value_type(),
        ValueType::Boolean
    );

    assert_eq!(
        RuntimeValue::Integer(42).value_type(),
        ValueType::Integer
    );

    assert_eq!(
        RuntimeValue::Text("hello".to_string()).value_type(),
        ValueType::Text
    );
}

//-----------------------------------------------------
// Runtime Identifiers
//-----------------------------------------------------

#[test]
fn identifier_values_report_their_schema_types() {
    let mut authority = NamespaceAuthority::new();
    let namespace = authority.allocate().unwrap().id();

    let entity_id = EntityId::new(namespace, 0);
    let level_id = LevelId::new(namespace, 0);

    assert_eq!(
        RuntimeValue::EntityId(entity_id).value_type(),
        ValueType::EntityId
    );

    assert_eq!(
        RuntimeValue::LevelId(level_id).value_type(),
        ValueType::LevelId
    );
}

//-----------------------------------------------------
// Spatial Values
//-----------------------------------------------------

#[test]
fn spatial_values_report_their_schema_types() {
    let mut authority = NamespaceAuthority::new();
    let namespace = authority.allocate().unwrap().id();

    let level_id = LevelId::new(namespace, 0);
    let position = Position::new(10, 20);
    let location = Location::new(level_id, position);

    assert_eq!(
        RuntimeValue::Position(position).value_type(),
        ValueType::Position
    );

    assert_eq!(
        RuntimeValue::Location(location).value_type(),
        ValueType::Location
    );
}

//-----------------------------------------------------
// Value Semantics
//-----------------------------------------------------

#[test]
fn different_value_types_are_not_equal() {
    assert_ne!(
        RuntimeValue::Integer(1),
        RuntimeValue::Boolean(true)
    );

    assert_ne!(
        RuntimeValue::Integer(42),
        RuntimeValue::Text("42".to_string())
    );
}

#[test]
fn runtime_values_can_be_cloned() {
    let original = RuntimeValue::Text(
        "activated".to_string()
    );

    let cloned = original.clone();

    assert_eq!(original, cloned);
}