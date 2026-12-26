//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::simulation::schedule::{
    SystemKey,
    SystemDescriptor,
    SystemCatalog,
    SystemCatalogError,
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
fn system_catalog_supports_empty_collection() {
    let catalog = SystemCatalog::new([]).unwrap();

    assert!(catalog.is_empty());
    assert_eq!(catalog.len(), 0);
}

#[test]
fn system_catalog_supports_forward_dependencies() {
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

    assert_eq!(catalog.len(), 3);

    assert!(catalog.contains(&key("base:movement")));

    let doors = catalog
        .get(&key("base:doors"))
        .unwrap();

    assert!(
        doors.dependencies().contains(
            &key("base:pressure_plates")
        )
    );

    assert!(
        catalog.get(&key("base:unknown")).is_none()
    );

    let keys: Vec<_> = catalog
        .iter()
        .map(|descriptor| descriptor.key().as_str())
        .collect();

    assert_eq!(
        keys,
        vec![
            "base:doors",
            "base:movement",
            "base:pressure_plates",
        ]
    );
}

#[test]
fn system_catalog_rejects_duplicate_systems() {
    let error = SystemCatalog::new([
        descriptor("base:movement", &[]),
        descriptor("base:movement", &[]),
    ])
    .unwrap_err();

    assert_eq!(
        error,
        SystemCatalogError::DuplicateSystem {
            key: key("base:movement"),
        }
    );
}

#[test]
fn system_catalog_rejects_unknown_dependency() {
    let error = SystemCatalog::new([
        descriptor(
            "base:doors",
            &["base:pressure_plates"],
        ),
    ])
    .unwrap_err();

    assert_eq!(
        error,
        SystemCatalogError::UnknownDependency {
            system: key("base:doors"),
            dependency: key("base:pressure_plates"),
        }
    );
}

#[test]
fn system_catalog_rejects_self_dependency() {
    let error = SystemCatalog::new([
        descriptor(
            "base:movement",
            &["base:movement"],
        ),
    ])
    .unwrap_err();

    assert_eq!(
        error,
        SystemCatalogError::SelfDependency {
            system: key("base:movement"),
        }
    );
}

