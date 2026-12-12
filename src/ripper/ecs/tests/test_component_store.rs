//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::runtime_id::RuntimeId;
use crate::ripper::core::store::Store;

use crate::ripper::ecs::component_store::ComponentStore;

//-----------------------------------------------------
// Test types
//-----------------------------------------------------

struct TestEntity;
struct TestComponent;

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn test_id() -> RuntimeId<TestEntity> {
    let mut authority = NamespaceAuthority::new();
    let namespace = authority.allocate().unwrap().id();

    RuntimeId::new(namespace, 0)
}

//-----------------------------------------------------
// ComponentStore construction
//-----------------------------------------------------

#[test]
fn new_component_store_is_empty() {
    let store =
        ComponentStore::<TestEntity, TestComponent>::new();

    assert!(store.is_empty());
}

#[test]
fn new_component_store_has_zero_components() {
    let store =
        ComponentStore::<TestEntity, TestComponent>::new();

    assert_eq!(store.len(), 0);
}

#[test]
fn default_component_store_is_empty() {
    let store =
        ComponentStore::<TestEntity, TestComponent>::default();

    assert!(store.is_empty());
    assert_eq!(store.len(), 0);
}

//-----------------------------------------------------
// Component attachment and lookup
//-----------------------------------------------------

#[test]
fn component_can_be_attached() {
    let mut store =
        ComponentStore::<TestEntity, TestComponent>::new();

    let id = test_id();

    assert!(store.attach(id, TestComponent).is_ok());

    assert_eq!(store.len(), 1);
    assert!(!store.is_empty());
    assert!(store.contains(id));
}

#[test]
fn attached_component_can_be_retrieved() {
    let mut store =
        ComponentStore::<TestEntity, u32>::new();

    let id = test_id();

    assert!(store.attach(id, 100).is_ok());
    assert_eq!(store.get(id), Some(&100));
}

#[test]
fn unknown_identity_has_no_component() {
    let store =
        ComponentStore::<TestEntity, u32>::new();

    let id = test_id();

    assert!(!store.contains(id));
    assert_eq!(store.get(id), None);
}

#[test]
fn duplicate_component_attachment_is_rejected() {
    let mut store =
        ComponentStore::<TestEntity, String>::new();

    let id = test_id();

    assert!(
        store.attach(id, String::from("original")).is_ok()
    );

    assert_eq!(
        store.attach(id, String::from("replacement")),
        Err(String::from("replacement")),
    );

    assert_eq!(store.len(), 1);

    assert_eq!(
        store.get(id).map(String::as_str),
        Some("original"),
    );
}

#[test]
fn different_identities_have_independent_components() {
    let mut store =
        ComponentStore::<TestEntity, u32>::new();

    let a = test_id();
    let b = RuntimeId::new(a.namespace(), 1);

    assert!(store.attach(a, 100).is_ok());
    assert!(store.attach(b, 50).is_ok());

    assert_eq!(store.len(), 2);
    assert_eq!(store.get(a), Some(&100));
    assert_eq!(store.get(b), Some(&50));
}

//-----------------------------------------------------
// Component mutation
//-----------------------------------------------------

#[test]
fn component_can_be_modified() {
    let mut store =
        ComponentStore::<TestEntity, u32>::new();

    let id = test_id();

    assert!(store.attach(id, 100).is_ok());

    *store.get_mut(id).unwrap() = 50;

    assert_eq!(store.get(id), Some(&50));
    assert_eq!(store.len(), 1);
}

#[test]
fn mutable_access_to_unknown_identity_returns_none() {
    let mut store =
        ComponentStore::<TestEntity, u32>::new();

    assert!(store.get_mut(test_id()).is_none());
}

//-----------------------------------------------------
// Component removal
//-----------------------------------------------------

#[test]
fn component_can_be_removed() {
    let mut store =
        ComponentStore::<TestEntity, String>::new();

    let id = test_id();

    assert!(
        store.attach(id, String::from("Vision")).is_ok()
    );

    assert_eq!(
        store.remove(id),
        Some(String::from("Vision")),
    );

    assert!(!store.contains(id));
    assert!(store.get(id).is_none());
    assert!(store.is_empty());
}

#[test]
fn removing_unknown_component_returns_none() {
    let mut store =
        ComponentStore::<TestEntity, u32>::new();

    let a = test_id();
    let b = RuntimeId::new(a.namespace(), 1);

    assert!(store.attach(a, 100).is_ok());

    assert_eq!(store.remove(b), None);
    assert_eq!(store.get(a), Some(&100));
    assert_eq!(store.len(), 1);
}

#[test]
fn component_can_be_reattached_to_same_identity() {
    let mut store =
        ComponentStore::<TestEntity, u32>::new();

    let id = test_id();

    assert!(store.attach(id, 100).is_ok());
    assert_eq!(store.remove(id), Some(100));

    assert!(store.attach(id, 200).is_ok());

    assert_eq!(store.get(id), Some(&200));
    assert_eq!(store.len(), 1);
}

//-----------------------------------------------------
// Component iteration
//-----------------------------------------------------

#[test]
fn component_iteration_preserves_identity_order() {
    let mut store =
        ComponentStore::<TestEntity, u32>::new();

    let a = test_id();
    let b = RuntimeId::new(a.namespace(), 1);

    assert!(store.attach(b, 50).is_ok());
    assert!(store.attach(a, 100).is_ok());

    let components: Vec<_> = store
        .iter()
        .map(|(id, component)| (id, *component))
        .collect();

    assert_eq!(
        components,
        vec![
            (a, 100),
            (b, 50),
        ],
    );
}

#[test]
fn components_can_be_modified_during_iteration() {
    let mut store =
        ComponentStore::<TestEntity, u32>::new();

    let a = test_id();
    let b = RuntimeId::new(a.namespace(), 1);

    assert!(store.attach(a, 100).is_ok());
    assert!(store.attach(b, 50).is_ok());

    for (_, component) in store.iter_mut() {
        *component += 10;
    }

    assert_eq!(store.get(a), Some(&110));
    assert_eq!(store.get(b), Some(&60));
    assert_eq!(store.len(), 2);
}

#[test]
fn empty_component_store_has_no_iteration_items() {
    let mut store =
        ComponentStore::<TestEntity, u32>::new();

    assert_eq!(store.iter().count(), 0);
    assert_eq!(store.iter_mut().count(), 0);
}

//-----------------------------------------------------
// Component identity isolation
//-----------------------------------------------------

#[test]
fn components_are_isolated_across_namespaces() {
    let mut authority = NamespaceAuthority::new();

    let namespace_a = authority.allocate().unwrap().id();
    let namespace_b = authority.allocate().unwrap().id();

    let a = RuntimeId::new(namespace_a, 0);
    let b = RuntimeId::new(namespace_b, 0);

    let mut store =
        ComponentStore::<TestEntity, u32>::new();

    assert!(store.attach(a, 100).is_ok());
    assert!(store.attach(b, 50).is_ok());

    assert_eq!(a.value(), b.value());
    assert_ne!(a, b);

    assert_eq!(store.len(), 2);
    assert_eq!(store.get(a), Some(&100));
    assert_eq!(store.get(b), Some(&50));
}

#[test]
fn components_are_isolated_across_authorities() {
    let a = test_id();
    let b = test_id();

    let mut store =
        ComponentStore::<TestEntity, u32>::new();

    assert!(store.attach(a, 100).is_ok());
    assert!(store.attach(b, 200).is_ok());

    assert_eq!(a.value(), b.value());
    assert_ne!(a, b);

    assert_eq!(store.len(), 2);
    assert_eq!(store.get(a), Some(&100));
    assert_eq!(store.get(b), Some(&200));
}

#[test]
fn foreign_identity_cannot_access_existing_component() {
    let a = test_id();
    let foreign = test_id();

    let mut store =
        ComponentStore::<TestEntity, u32>::new();

    assert!(store.attach(a, 100).is_ok());

    assert!(!store.contains(foreign));
    assert!(store.get(foreign).is_none());
    assert!(store.get_mut(foreign).is_none());
    assert!(store.remove(foreign).is_none());

    assert_eq!(store.get(a), Some(&100));
    assert_eq!(store.len(), 1);
}

//-----------------------------------------------------
// Component type independence
//-----------------------------------------------------

#[test]
fn same_entity_can_have_different_component_types() {
    let id = test_id();

    let mut numbers =
        ComponentStore::<TestEntity, u32>::new();

    let mut strings =
        ComponentStore::<TestEntity, String>::new();

    assert!(numbers.attach(id, 100).is_ok());

    assert!(
        strings.attach(id, String::from("Vision")).is_ok()
    );

    assert_eq!(numbers.get(id), Some(&100));

    assert_eq!(
        strings.get(id).map(String::as_str),
        Some("Vision"),
    );

    assert_eq!(numbers.remove(id), Some(100));

    assert!(numbers.is_empty());
    assert!(strings.contains(id));
}

//-----------------------------------------------------
// Runtime storage integration
//-----------------------------------------------------

#[test]
fn component_store_accepts_allocated_runtime_identity() {
    let mut authority = NamespaceAuthority::new();

    let token = authority.allocate().unwrap();

    let mut entities = Store::<TestEntity>::new(token);

    let id = entities.insert(TestEntity).ok().unwrap();

    let mut components =
        ComponentStore::<TestEntity, u32>::new();

    assert!(components.attach(id, 100).is_ok());

    assert!(entities.contains(id));
    assert_eq!(components.get(id), Some(&100));

    assert_eq!(components.remove(id), Some(100));

    assert!(entities.contains(id));
    assert!(components.is_empty());
}