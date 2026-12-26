//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::simulation::schedule::{
    SystemKey,
    SystemKeyError,
    SystemDescriptor,
};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn system_key_preserves_symbolic_identity() {
    let key = SystemKey::new("base:movement").unwrap();

    assert_eq!(key.as_str(), "base:movement");

    assert_eq!(
        key,
        SystemKey::new("base:movement").unwrap()
    );

    assert_ne!(
        key,
        SystemKey::new("base:doors").unwrap()
    );
}

#[test]
fn system_key_rejects_invalid_names() {
    assert_eq!(
        SystemKey::new(""),
        Err(SystemKeyError::Empty)
    );

    assert_eq!(
        SystemKey::new("base:movement system"),
        Err(SystemKeyError::ContainsWhitespace)
    );

    assert_eq!(
        SystemKey::new(" base:movement"),
        Err(SystemKeyError::ContainsWhitespace)
    );
}

#[test]
fn system_descriptor_preserves_distinct_dependencies() {
    let doors = SystemKey::new("base:doors").unwrap();

    let movement =
        SystemKey::new("base:movement").unwrap();

    let pressure_plates =
        SystemKey::new("base:pressure_plates").unwrap();

    let descriptor = SystemDescriptor::new(
        doors.clone(),
        [
            movement.clone(),
            pressure_plates.clone(),
            movement.clone(),
        ],
    );

    assert_eq!(descriptor.key(), &doors);

    assert_eq!(descriptor.dependencies().len(), 2);

    assert!(
        descriptor.dependencies().contains(&movement)
    );

    assert!(
        descriptor.dependencies().contains(&pressure_plates)
    );
}

#[test]
fn system_descriptor_supports_no_dependencies() {
    let key = SystemKey::new("base:energy").unwrap();

    let descriptor = SystemDescriptor::new(key, []);

    assert!(descriptor.dependencies().is_empty());
}