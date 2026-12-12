//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::runtime_id::RuntimeId;

use crate::ripper::ecs::component_registry::ComponentRegistry;

//-----------------------------------------------------
// Test types
//-----------------------------------------------------

struct TestEntity;
struct TestHealth;
struct TestVision;

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn test_id() -> RuntimeId<TestEntity> {
    let mut authority = NamespaceAuthority::new();
    let namespace = authority.allocate().unwrap().id();

    RuntimeId::new(namespace, 0)
}

//-----------------------------------------------------
// ComponentRegistry construction
//-----------------------------------------------------

#[test]
fn new_component_registry_is_empty() {
    let registry =
        ComponentRegistry::<TestEntity>::new();

    assert!(registry.is_empty());
}

#[test]
fn new_component_registry_has_zero_registered_types() {
    let registry =
        ComponentRegistry::<TestEntity>::new();

    assert_eq!(registry.len(), 0);
}

#[test]
fn default_component_registry_is_empty() {
    let registry =
        ComponentRegistry::<TestEntity>::default();

    assert!(registry.is_empty());
    assert_eq!(registry.len(), 0);
}

//-----------------------------------------------------
// Component type registration
//-----------------------------------------------------

#[test]
fn component_type_can_be_registered() {
    let mut registry =
        ComponentRegistry::<TestEntity>::new();

    assert!(registry.register::<TestHealth>());

    assert!(registry.is_registered::<TestHealth>());
    assert_eq!(registry.len(), 1);
    assert!(!registry.is_empty());
}

#[test]
fn unregistered_component_type_is_not_present() {
    let registry =
        ComponentRegistry::<TestEntity>::new();

    assert!(!registry.is_registered::<TestHealth>());
}

#[test]
fn different_component_types_can_be_registered() {
    let mut registry =
        ComponentRegistry::<TestEntity>::new();

    assert!(registry.register::<TestHealth>());
    assert!(registry.register::<TestVision>());

    assert!(registry.is_registered::<TestHealth>());
    assert!(registry.is_registered::<TestVision>());

    assert_eq!(registry.len(), 2);
}

#[test]
fn duplicate_component_registration_is_rejected() {
    let mut registry =
        ComponentRegistry::<TestEntity>::new();

    assert!(registry.register::<TestHealth>());
    assert!(!registry.register::<TestHealth>());

    assert!(registry.is_registered::<TestHealth>());
    assert_eq!(registry.len(), 1);
}

//-----------------------------------------------------
// Typed component store access
//-----------------------------------------------------

#[test]
fn registered_component_store_can_be_accessed() {
    let mut registry =
        ComponentRegistry::<TestEntity>::new();

    assert!(registry.register::<TestHealth>());

    let store = registry
        .get_store::<TestHealth>()
        .unwrap();

    assert!(store.is_empty());
}

#[test]
fn unregistered_component_store_returns_none() {
    let mut registry =
        ComponentRegistry::<TestEntity>::new();

    assert!(registry.get_store::<TestHealth>().is_none());

    assert!(
        registry.get_store_mut::<TestHealth>().is_none()
    );
}

#[test]
fn registered_component_store_can_be_modified() {
    let mut registry =
        ComponentRegistry::<TestEntity>::new();

    let id = test_id();

    assert!(registry.register::<u32>());

    let store = registry.get_store_mut::<u32>().unwrap();

    assert!(store.attach(id, 100).is_ok());

    let store = registry.get_store::<u32>().unwrap();

    assert_eq!(store.get(id), Some(&100));
}

#[test]
fn different_component_stores_remain_independent() {
    let mut registry =
        ComponentRegistry::<TestEntity>::new();

    let id = test_id();

    assert!(registry.register::<u32>());
    assert!(registry.register::<String>());

    let numbers = registry.get_store_mut::<u32>().unwrap();

    assert!(numbers.attach(id, 100).is_ok());

    let strings = registry.get_store_mut::<String>().unwrap();

    assert!(
        strings.attach(id, String::from("Vision")).is_ok()
    );

    let numbers = registry.get_store::<u32>().unwrap();
    let strings = registry.get_store::<String>().unwrap();

    assert_eq!(numbers.get(id), Some(&100));

    assert_eq!(
        strings.get(id).map(String::as_str),
        Some("Vision"),
    );
}

#[test]
fn duplicate_registration_preserves_existing_components() {
    let mut registry =
        ComponentRegistry::<TestEntity>::new();

    let id = test_id();

    assert!(registry.register::<u32>());

    let store = registry.get_store_mut::<u32>().unwrap();

    assert!(store.attach(id, 100).is_ok());

    assert!(!registry.register::<u32>());

    let store = registry.get_store::<u32>().unwrap();

    assert_eq!(store.get(id), Some(&100));
    assert_eq!(store.len(), 1);
    assert_eq!(registry.len(), 1);
}

//-----------------------------------------------------
// Generic component cleanup
//-----------------------------------------------------

#[test]
fn removing_from_empty_registry_returns_zero() {
    let mut registry =
        ComponentRegistry::<TestEntity>::new();

    assert_eq!(registry.remove_all(test_id()), 0);
}

#[test]
fn remove_all_removes_different_component_types() {
    let mut registry =
        ComponentRegistry::<TestEntity>::new();

    let id = test_id();

    registry.register::<u32>();
    registry.register::<String>();

    assert!(
        registry.get_store_mut::<u32>()
            .unwrap()
            .attach(id, 100)
            .is_ok()
    );

    assert!(
        registry.get_store_mut::<String>()
            .unwrap()
            .attach(id, String::from("Vision"))
            .is_ok()
    );

    assert_eq!(registry.remove_all(id), 2);

    assert!(
        registry.get_store::<u32>()
            .unwrap()
            .is_empty()
    );

    assert!(
        registry.get_store::<String>()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn remove_all_preserves_other_entities_components() {
    let mut registry =
        ComponentRegistry::<TestEntity>::new();

    let a = test_id();
    let b = RuntimeId::new(a.namespace(), 1);

    registry.register::<u32>();

    let store = registry.get_store_mut::<u32>().unwrap();

    assert!(store.attach(a, 100).is_ok());
    assert!(store.attach(b, 200).is_ok());

    assert_eq!(registry.remove_all(a), 1);

    let store = registry.get_store::<u32>().unwrap();

    assert!(store.get(a).is_none());
    assert_eq!(store.get(b), Some(&200));
    assert_eq!(store.len(), 1);
}

#[test]
fn remove_all_preserves_registered_component_types() {
    let mut registry =
        ComponentRegistry::<TestEntity>::new();

    let id = test_id();

    registry.register::<u32>();
    registry.register::<String>();

    assert!(
        registry.get_store_mut::<u32>()
            .unwrap()
            .attach(id, 100)
            .is_ok()
    );

    assert_eq!(registry.remove_all(id), 1);
    assert_eq!(registry.remove_all(id), 0);

    assert!(registry.is_registered::<u32>());
    assert!(registry.is_registered::<String>());
    assert_eq!(registry.len(), 2);

    assert!(
        registry.get_store_mut::<u32>()
            .unwrap()
            .attach(id, 200)
            .is_ok()
    );
}

#[test]
fn foreign_identity_cannot_remove_components() {
    let mut registry =
        ComponentRegistry::<TestEntity>::new();

    let id = test_id();
    let foreign = test_id();

    registry.register::<u32>();

    assert_eq!(id.value(), foreign.value());
    assert_ne!(id, foreign);

    assert!(
        registry.get_store_mut::<u32>()
            .unwrap()
            .attach(id, 100)
            .is_ok()
    );

    assert_eq!(registry.remove_all(foreign), 0);

    assert_eq!(
        registry.get_store::<u32>()
            .unwrap()
            .get(id),
        Some(&100),
    );
}