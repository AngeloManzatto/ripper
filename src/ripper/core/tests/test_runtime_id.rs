//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::{NamespaceAuthority, NamespaceId, NamespaceToken};

use std::collections::{BTreeSet, HashSet};
use std::mem::size_of;

use crate::ripper::core::runtime_id::{IdAllocator, RuntimeId};

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn namespace_token() -> NamespaceToken {
    NamespaceAuthority::new().allocate().unwrap()
}

fn namespace() -> NamespaceId {
    namespace_token().id()
}

//-----------------------------------------------------
// Test types
//-----------------------------------------------------

struct ObjectA;
struct ObjectB;

//-----------------------------------------------------
// RuntimeId
//-----------------------------------------------------

#[test]
fn runtime_id_preserves_its_value() {
    let namespace = namespace();
    let id = RuntimeId::<ObjectA>::new(namespace, 42);

    assert_eq!(id.value(), 42);
}

#[test]
fn runtime_id_accepts_zero() {
    let namespace = namespace();
    let id = RuntimeId::<ObjectA>::new(namespace, 0);

    assert_eq!(id.value(), 0);
}

#[test]
fn runtime_id_accepts_maximum_value() {
    let namespace = namespace();
    let id = RuntimeId::<ObjectA>::new(namespace, u64::MAX);

    assert_eq!(id.value(), u64::MAX);
}

#[test]
fn runtime_ids_with_equal_values_are_equal() {
    let namespace = namespace();
    let a = RuntimeId::<ObjectA>::new(namespace, 42);
    let b = RuntimeId::<ObjectA>::new(namespace, 42);

    assert_eq!(a, b);
}

#[test]
fn runtime_ids_with_different_values_are_distinct() {
    let namespace = namespace();
    let a = RuntimeId::<ObjectA>::new(namespace, 42);
    let b = RuntimeId::<ObjectA>::new(namespace, 43);

    assert_ne!(a, b);
}

#[test]
fn runtime_id_is_copyable() {
    let namespace = namespace();
    let a = RuntimeId::<ObjectA>::new(namespace, 42);
    let b = a;

    assert_eq!(a, b);
}

#[test]
fn runtime_id_is_cloneable() {
    let namespace = namespace();
    let a = RuntimeId::<ObjectA>::new(namespace, 42);
    let b = a.clone();

    assert_eq!(a, b);
}

#[test]
fn runtime_ids_are_hashable() {
    let namespace = namespace();
    let mut ids = HashSet::new();

    assert!(ids.insert(RuntimeId::<ObjectA>::new(namespace, 1)));
    assert!(ids.insert(RuntimeId::<ObjectA>::new(namespace, 2)));
    assert!(!ids.insert(RuntimeId::<ObjectA>::new(namespace, 1)));

    assert_eq!(ids.len(), 2);
}

#[test]
fn runtime_ids_are_orderable() {
    let namespace = namespace();
    let mut ids = BTreeSet::new();

    ids.insert(RuntimeId::<ObjectA>::new(namespace, 3));
    ids.insert(RuntimeId::<ObjectA>::new(namespace, 1));
    ids.insert(RuntimeId::<ObjectA>::new(namespace, 2));

    let values: Vec<u64> = ids.into_iter().map(|id| id.value()).collect();

    assert_eq!(values, vec![1, 2, 3]);
}

#[test]
fn runtime_id_supports_different_object_kinds() {
    let namespace = namespace();
    let a = RuntimeId::<ObjectA>::new(namespace, 42);
    let b = RuntimeId::<ObjectB>::new(namespace, 42);

    assert_eq!(a.value(), b.value());
}

#[test]
fn runtime_id_has_no_type_marker_memory_overhead() {
    assert_eq!(
        size_of::<RuntimeId<ObjectA>>(),
        size_of::<(NamespaceId, u64)>()
    );

    assert_eq!(
        size_of::<RuntimeId<ObjectB>>(),
        size_of::<(NamespaceId, u64)>()
    );
}

#[test]
fn runtime_id_supports_debug_formatting() {
    let namespace = namespace();
    let id = RuntimeId::<ObjectA>::new(namespace, 42);

    assert_eq!(
        format!("{:?}", id),
        format!("RuntimeId {{ namespace: {:?}, value: 42 }}", namespace)
    );
}

#[test]
fn runtime_id_preserves_namespace() {
    let namespace = namespace();
    let id = RuntimeId::<ObjectA>::new(namespace, 42);

    assert_eq!(id.namespace(), namespace);
}

#[test]
fn equal_local_values_in_different_namespaces_are_distinct() {
    let mut authority = NamespaceAuthority::new();
    let a = RuntimeId::<ObjectA>::new(authority.allocate().unwrap().id(), 42);
    let b = RuntimeId::<ObjectA>::new(authority.allocate().unwrap().id(), 42);

    assert_ne!(a, b);
}

#[test]
fn equal_namespace_numbers_in_different_authorities_are_distinct() {
    let a = RuntimeId::<ObjectA>::new(namespace(), 42);
    let b = RuntimeId::<ObjectA>::new(namespace(), 42);

    assert_eq!(a.namespace().value(), b.namespace().value());
    assert_ne!(a.namespace().authority(), b.namespace().authority());
    assert_ne!(a, b);
}

#[test]
fn hash_set_preserves_equal_local_values_across_namespaces() {
    let mut authority = NamespaceAuthority::new();
    let a = RuntimeId::<ObjectA>::new(authority.allocate().unwrap().id(), 0);
    let b = RuntimeId::<ObjectA>::new(authority.allocate().unwrap().id(), 0);

    let mut ids = HashSet::new();
    assert!(ids.insert(a));
    assert!(ids.insert(b));
    assert!(!ids.insert(a));
    assert_eq!(ids.len(), 2);
}

#[test]
fn btree_set_preserves_equal_local_values_across_namespaces() {
    let mut authority = NamespaceAuthority::new();
    let a = RuntimeId::<ObjectA>::new(authority.allocate().unwrap().id(), 0);
    let b = RuntimeId::<ObjectA>::new(authority.allocate().unwrap().id(), 0);

    let mut ids = BTreeSet::new();
    assert!(ids.insert(b));
    assert!(ids.insert(a));
    assert!(!ids.insert(a));
    assert_eq!(ids.into_iter().collect::<Vec<_>>(), vec![a, b]);
}

//-----------------------------------------------------
// IdAllocator
//-----------------------------------------------------

#[test]
fn allocator_starts_at_zero() {
    let mut allocator = IdAllocator::<ObjectA>::new(namespace_token());

    assert_eq!(
        allocator.allocate(),
        Some(RuntimeId::new(allocator.namespace(), 0))
    );
}

#[test]
fn allocator_produces_sequential_ids() {
    let mut allocator = IdAllocator::<ObjectA>::new(namespace_token());

    assert_eq!(
        allocator.allocate(),
        Some(RuntimeId::new(allocator.namespace(), 0))
    );
    assert_eq!(
        allocator.allocate(),
        Some(RuntimeId::new(allocator.namespace(), 1))
    );
    assert_eq!(
        allocator.allocate(),
        Some(RuntimeId::new(allocator.namespace(), 2))
    );
}

#[test]
fn allocator_produces_unique_ids() {
    let mut allocator = IdAllocator::<ObjectA>::new(namespace_token());
    let mut ids = HashSet::new();

    for _ in 0..10_000 {
        assert!(ids.insert(allocator.allocate().unwrap()));
    }

    assert_eq!(ids.len(), 10_000);
}

#[test]
fn allocator_local_sequence_is_deterministic() {
    let mut authority = NamespaceAuthority::new();
    let mut a = IdAllocator::<ObjectA>::new(authority.allocate().unwrap());
    let mut b = IdAllocator::<ObjectA>::new(authority.allocate().unwrap());

    for expected in 0..100 {
        let id_a = a.allocate().unwrap();
        let id_b = b.allocate().unwrap();

        assert_eq!(id_a.value(), expected);
        assert_eq!(id_b.value(), expected);
        assert_ne!(id_a, id_b);
    }
}

#[test]
fn allocators_of_same_kind_have_independent_state() {
    let mut authority = NamespaceAuthority::new();
    let mut a = IdAllocator::<ObjectA>::new(authority.allocate().unwrap());
    let mut b = IdAllocator::<ObjectA>::new(authority.allocate().unwrap());

    assert_ne!(a.namespace(), b.namespace());

    assert_eq!(a.allocate(), Some(RuntimeId::new(a.namespace(), 0)));
    assert_eq!(a.allocate(), Some(RuntimeId::new(a.namespace(), 1)));
    assert_eq!(b.allocate(), Some(RuntimeId::new(b.namespace(), 0)));
    assert_eq!(a.allocate(), Some(RuntimeId::new(a.namespace(), 2)));
    assert_eq!(b.allocate(), Some(RuntimeId::new(b.namespace(), 1)));
}

#[test]
fn allocators_support_different_object_kinds() {
    let mut a = IdAllocator::<ObjectA>::new(namespace_token());
    let mut b = IdAllocator::<ObjectB>::new(namespace_token());

    let id_a: RuntimeId<ObjectA> = a.allocate().unwrap();
    let id_b: RuntimeId<ObjectB> = b.allocate().unwrap();

    assert_eq!(id_a.value(), 0);
    assert_eq!(id_b.value(), 0);
}

#[test]
fn allocator_preserves_issued_namespace() {
    let token = namespace_token();
    let namespace = token.id();
    let mut allocator = IdAllocator::<ObjectA>::new(token);

    assert_eq!(allocator.namespace(), namespace);
    assert_eq!(allocator.allocate(), Some(RuntimeId::new(namespace, 0)));
}

#[test]
fn allocator_supports_debug_without_object_debug() {
    let allocator = IdAllocator::<ObjectA>::new(namespace_token());

    assert_eq!(
        format!("{:?}", allocator),
        format!(
            "IdAllocator {{ namespace: {:?}, next: Some(0) }}",
            allocator.namespace()
        )
    );
}

#[test]
fn allocators_from_different_authorities_cannot_alias() {
    let mut a = IdAllocator::<ObjectA>::new(namespace_token());
    let mut b = IdAllocator::<ObjectA>::new(namespace_token());

    let id_a = a.allocate().unwrap();
    let id_b = b.allocate().unwrap();

    assert_eq!(id_a.value(), id_b.value());
    assert_eq!(id_a.namespace().value(), id_b.namespace().value());
    assert_ne!(id_a, id_b);
}

#[test]
fn identity_collections_preserve_equal_local_values_across_authorities() {
    let a = RuntimeId::<ObjectA>::new(namespace(), 0);
    let b = RuntimeId::<ObjectA>::new(namespace(), 0);

    assert_eq!(a.namespace().value(), b.namespace().value());
    assert_ne!(a.namespace().authority(), b.namespace().authority());

    let mut hashed = HashSet::new();
    let mut ordered = BTreeSet::new();

    for id in [a, b] {
        assert!(hashed.insert(id));
        assert!(ordered.insert(id));
    }

    assert_eq!(hashed.len(), 2);
    assert_eq!(ordered.len(), 2);
}
