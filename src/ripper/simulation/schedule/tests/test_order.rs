//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::simulation::schedule::{
    SystemKey,
    SystemDescriptor,
    SystemCatalog,
    ScheduleOrderError,
    topological_order,
};

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn key(name: &str) -> SystemKey {
    SystemKey::new(name).unwrap()
}

fn descriptor(
    name: &str,
    dependencies: &[&str],
) -> SystemDescriptor {
    SystemDescriptor::new(
        key(name),
        dependencies.iter().copied().map(key),
    )
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn topological_order_supports_empty_catalog() {
    let catalog = SystemCatalog::new([]).unwrap();

    let order = topological_order(&catalog).unwrap();

    assert!(order.is_empty());
}

#[test]
fn topological_order_respects_dependency_chain() {
    let catalog = SystemCatalog::new([
        descriptor("base:doors", &["base:pressure_plates"]),

        descriptor(
            "base:pressure_plates",
            &["base:movement"],
        ),

        descriptor("base:movement", &[]),
    ])
    .unwrap();

    let order = topological_order(&catalog).unwrap();

    assert_eq!(
        order,
        vec![
            key("base:movement"),
            key("base:pressure_plates"),
            key("base:doors"),
        ]
    );
}

#[test]
fn topological_order_is_independent_of_registration_order() {
    let first_catalog = SystemCatalog::new([
        descriptor("base:movement", &[]),
        descriptor("base:energy", &[]),
        descriptor("base:combat", &[]),
    ])
    .unwrap();

    let second_catalog = SystemCatalog::new([
        descriptor("base:combat", &[]),
        descriptor("base:movement", &[]),
        descriptor("base:energy", &[]),
    ])
    .unwrap();

    let first = topological_order(&first_catalog).unwrap();
    let second = topological_order(&second_catalog).unwrap();

    assert_eq!(first, second);

    assert_eq!(
        first,
        vec![
            key("base:combat"),
            key("base:energy"),
            key("base:movement"),
        ]
    );
}

#[test]
fn topological_order_waits_for_all_dependencies() {
    let catalog = SystemCatalog::new([
        descriptor(
            "base:doors",
            &["base:plate_a", "base:plate_b"],
        ),

        descriptor("base:plate_b", &["base:movement"]),

        descriptor("base:movement", &[]),

        descriptor("base:plate_a", &["base:movement"]),
    ])
    .unwrap();

    let order = topological_order(&catalog).unwrap();

    assert_eq!(
        order,
        vec![
            key("base:movement"),
            key("base:plate_a"),
            key("base:plate_b"),
            key("base:doors"),
        ]
    );
}

#[test]
fn topological_order_rejects_circular_dependencies() {
    let catalog = SystemCatalog::new([
        descriptor("base:a", &["base:b"]),
        descriptor("base:b", &["base:a"]),
        descriptor("base:c", &["base:b"]),
        descriptor("base:independent", &[]),
    ])
    .unwrap();

    let error = topological_order(&catalog).unwrap_err();

    assert_eq!(
        error,
        ScheduleOrderError::CyclicDependencies {
            blocked: vec![
                key("base:a"),
                key("base:b"),
                key("base:c"),
            ],
        }
    );
}

