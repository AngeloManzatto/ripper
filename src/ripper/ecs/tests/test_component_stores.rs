//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::runtime_id::RuntimeId;

use crate::ripper::ecs::component_stores::ComponentStores;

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
// ComponentStores construction
//-----------------------------------------------------

#[test]
fn new_component_stores_is_empty() {
    let stores =
        ComponentStores::<TestEntity>::new();

    assert!(stores.is_empty());
}

#[test]
fn new_component_stores_has_zero_registered_types() {
    let stores =
        ComponentStores::<TestEntity>::new();

    assert_eq!(stores.len(), 0);
}

#[test]
fn default_component_stores_is_empty() {
    let stores =
        ComponentStores::<TestEntity>::default();

    assert!(stores.is_empty());
    assert_eq!(stores.len(), 0);
}

//-----------------------------------------------------
// Component type registration
//-----------------------------------------------------

#[test]
fn component_type_can_be_registered() {
    let mut stores =
        ComponentStores::<TestEntity>::new();

    assert!(stores.register::<TestHealth>());

    assert!(stores.is_registered::<TestHealth>());
    assert_eq!(stores.len(), 1);
    assert!(!stores.is_empty());
}

#[test]
fn unregistered_component_type_is_not_present() {
    let stores =
        ComponentStores::<TestEntity>::new();

    assert!(!stores.is_registered::<TestHealth>());
}

#[test]
fn different_component_types_can_be_registered() {
    let mut stores =
        ComponentStores::<TestEntity>::new();

    assert!(stores.register::<TestHealth>());
    assert!(stores.register::<TestVision>());

    assert!(stores.is_registered::<TestHealth>());
    assert!(stores.is_registered::<TestVision>());

    assert_eq!(stores.len(), 2);
}

#[test]
fn duplicate_component_registration_is_rejected() {
    let mut stores =
        ComponentStores::<TestEntity>::new();

    assert!(stores.register::<TestHealth>());
    assert!(!stores.register::<TestHealth>());

    assert!(stores.is_registered::<TestHealth>());
    assert_eq!(stores.len(), 1);
}

//-----------------------------------------------------
// Typed component store access
//-----------------------------------------------------

#[test]
fn registered_component_store_can_be_accessed() {
    let mut stores =
        ComponentStores::<TestEntity>::new();

    assert!(stores.register::<TestHealth>());

    let store = stores
        .get_store::<TestHealth>()
        .unwrap();

    assert!(store.is_empty());
}

#[test]
fn unregistered_component_store_returns_none() {
    let mut stores =
        ComponentStores::<TestEntity>::new();

    assert!(stores.get_store::<TestHealth>().is_none());

    assert!(
        stores.get_store_mut::<TestHealth>().is_none()
    );
}

#[test]
fn registered_component_store_can_be_modified() {
    let mut stores =
        ComponentStores::<TestEntity>::new();

    let id = test_id();

    assert!(stores.register::<u32>());

    let store = stores.get_store_mut::<u32>().unwrap();

    assert!(store.attach(id, 100).is_ok());

    let store = stores.get_store::<u32>().unwrap();

    assert_eq!(store.get(id), Some(&100));
}

#[test]
fn different_component_stores_remain_independent() {
    let mut stores =
        ComponentStores::<TestEntity>::new();

    let id = test_id();

    assert!(stores.register::<u32>());
    assert!(stores.register::<String>());

    let numbers = stores.get_store_mut::<u32>().unwrap();

    assert!(numbers.attach(id, 100).is_ok());

    let strings = stores.get_store_mut::<String>().unwrap();

    assert!(
        strings.attach(id, String::from("Vision")).is_ok()
    );

    let numbers = stores.get_store::<u32>().unwrap();
    let strings = stores.get_store::<String>().unwrap();

    assert_eq!(numbers.get(id), Some(&100));

    assert_eq!(
        strings.get(id).map(String::as_str),
        Some("Vision"),
    );
}

#[test]
fn duplicate_registration_preserves_existing_components() {
    let mut stores =
        ComponentStores::<TestEntity>::new();

    let id = test_id();

    assert!(stores.register::<u32>());

    let store = stores.get_store_mut::<u32>().unwrap();

    assert!(store.attach(id, 100).is_ok());

    assert!(!stores.register::<u32>());

    let store = stores.get_store::<u32>().unwrap();

    assert_eq!(store.get(id), Some(&100));
    assert_eq!(store.len(), 1);
    assert_eq!(stores.len(), 1);
}

//-----------------------------------------------------
// Generic component cleanup
//-----------------------------------------------------

#[test]
fn removing_from_empty_stores_returns_zero() {
    let mut stores =
        ComponentStores::<TestEntity>::new();

    assert_eq!(stores.remove_all(test_id()), 0);
}

#[test]
fn remove_all_removes_different_component_types() {
    let mut stores =
        ComponentStores::<TestEntity>::new();

    let id = test_id();

    stores.register::<u32>();
    stores.register::<String>();

    assert!(
        stores.get_store_mut::<u32>()
            .unwrap()
            .attach(id, 100)
            .is_ok()
    );

    assert!(
        stores.get_store_mut::<String>()
            .unwrap()
            .attach(id, String::from("Vision"))
            .is_ok()
    );

    assert_eq!(stores.remove_all(id), 2);

    assert!(
        stores.get_store::<u32>()
            .unwrap()
            .is_empty()
    );

    assert!(
        stores.get_store::<String>()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn remove_all_preserves_other_entities_components() {
    let mut stores =
        ComponentStores::<TestEntity>::new();

    let a = test_id();
    let b = RuntimeId::new(a.namespace(), 1);

    stores.register::<u32>();

    let store = stores.get_store_mut::<u32>().unwrap();

    assert!(store.attach(a, 100).is_ok());
    assert!(store.attach(b, 200).is_ok());

    assert_eq!(stores.remove_all(a), 1);

    let store = stores.get_store::<u32>().unwrap();

    assert!(store.get(a).is_none());
    assert_eq!(store.get(b), Some(&200));
    assert_eq!(store.len(), 1);
}

#[test]
fn remove_all_preserves_registered_component_types() {
    let mut stores =
        ComponentStores::<TestEntity>::new();

    let id = test_id();

    stores.register::<u32>();
    stores.register::<String>();

    assert!(
        stores.get_store_mut::<u32>()
            .unwrap()
            .attach(id, 100)
            .is_ok()
    );

    assert_eq!(stores.remove_all(id), 1);
    assert_eq!(stores.remove_all(id), 0);

    assert!(stores.is_registered::<u32>());
    assert!(stores.is_registered::<String>());
    assert_eq!(stores.len(), 2);

    assert!(
        stores.get_store_mut::<u32>()
            .unwrap()
            .attach(id, 200)
            .is_ok()
    );
}

#[test]
fn foreign_identity_cannot_remove_components() {
    let mut stores =
        ComponentStores::<TestEntity>::new();

    let id = test_id();
    let foreign = test_id();

    stores.register::<u32>();

    assert_eq!(id.value(), foreign.value());
    assert_ne!(id, foreign);

    assert!(
        stores.get_store_mut::<u32>()
            .unwrap()
            .attach(id, 100)
            .is_ok()
    );

    assert_eq!(stores.remove_all(foreign), 0);

    assert_eq!(
        stores.get_store::<u32>()
            .unwrap()
            .get(id),
        Some(&100),
    );
}