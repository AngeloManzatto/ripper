//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::simulation::schedule::{
    SystemKey,
    SystemDescriptor,
    SystemCatalog,
    SystemSchedule,
    ScheduleOrderError,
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
fn system_schedule_supports_empty_catalog() {
    let catalog = SystemCatalog::new([]).unwrap();

    let schedule = SystemSchedule::new(catalog).unwrap();

    assert!(schedule.is_empty());
    assert_eq!(schedule.len(), 0);
    assert!(schedule.order().is_empty());
    assert!(schedule.catalog().is_empty());
}

#[test]
fn system_schedule_preserves_dependency_order() {
    let catalog = SystemCatalog::new([
        descriptor(
            "base:doors",
            &["base:pressure_plates"],
        ),

        descriptor(
            "base:pressure_plates",
            &["base:movement"],
        ),

        descriptor("base:movement", &[]),
    ])
    .unwrap();

    let schedule = SystemSchedule::new(catalog).unwrap();

    assert_eq!(schedule.len(), 3);

    assert_eq!(
        schedule.order(),
        &[
            key("base:movement"),
            key("base:pressure_plates"),
            key("base:doors"),
        ]
    );

    assert_eq!(schedule.catalog().len(), 3);
}

#[test]
fn system_schedule_iterates_descriptors_in_execution_order() {
    let catalog = SystemCatalog::new([
        descriptor("base:doors", &["base:movement"]),
        descriptor("base:movement", &[]),
    ])
    .unwrap();

    let schedule = SystemSchedule::new(catalog).unwrap();

    let descriptors: Vec<_> = schedule.iter().collect();

    assert_eq!(descriptors.len(), 2);

    assert_eq!(
        descriptors[0].key(),
        &key("base:movement")
    );

    assert_eq!(
        descriptors[1].key(),
        &key("base:doors")
    );

    // Iteration returns the original catalog descriptors.
    for descriptor in descriptors {
        let original = schedule
            .catalog()
            .get(descriptor.key())
            .unwrap();

        assert!(std::ptr::eq(descriptor, original));
    }
}

#[test]
fn system_schedule_rejects_cyclic_catalog() {
    let catalog = SystemCatalog::new([
        descriptor("base:a", &["base:b"]),
        descriptor("base:b", &["base:a"]),
    ])
    .unwrap();

    let error = SystemSchedule::new(catalog).unwrap_err();

    assert_eq!(
        error,
        ScheduleOrderError::CyclicDependencies {
            blocked: vec![
                key("base:a"),
                key("base:b"),
            ],
        }
    );
}

