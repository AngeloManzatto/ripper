//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::{BTreeSet, HashSet};
use std::mem::size_of;

use crate::ripper::core::runtime_id::{
    RuntimeId,
    IdAllocator,
};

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
    let id = RuntimeId::<ObjectA>::new(42);

    assert_eq!(id.value(), 42);
}

#[test]
fn runtime_id_accepts_zero() {
    let id = RuntimeId::<ObjectA>::new(0);

    assert_eq!(id.value(), 0);
}

#[test]
fn runtime_id_accepts_maximum_value() {
    let id = RuntimeId::<ObjectA>::new(u64::MAX);

    assert_eq!(id.value(), u64::MAX);
}

#[test]
fn runtime_ids_with_equal_values_are_equal() {
    let a = RuntimeId::<ObjectA>::new(42);
    let b = RuntimeId::<ObjectA>::new(42);

    assert_eq!(a, b);
}

#[test]
fn runtime_ids_with_different_values_are_distinct() {
    let a = RuntimeId::<ObjectA>::new(42);
    let b = RuntimeId::<ObjectA>::new(43);

    assert_ne!(a, b);
}

#[test]
fn runtime_id_is_copyable() {
    let a = RuntimeId::<ObjectA>::new(42);
    let b = a;

    assert_eq!(a, b);
}

#[test]
fn runtime_id_is_cloneable() {
    let a = RuntimeId::<ObjectA>::new(42);
    let b = a.clone();

    assert_eq!(a, b);
}

#[test]
fn runtime_ids_are_hashable() {
    let mut ids = HashSet::new();

    assert!(ids.insert(RuntimeId::<ObjectA>::new(1)));
    assert!(ids.insert(RuntimeId::<ObjectA>::new(2)));
    assert!(!ids.insert(RuntimeId::<ObjectA>::new(1)));

    assert_eq!(ids.len(), 2);
}

#[test]
fn runtime_ids_are_orderable() {
    let mut ids = BTreeSet::new();

    ids.insert(RuntimeId::<ObjectA>::new(3));
    ids.insert(RuntimeId::<ObjectA>::new(1));
    ids.insert(RuntimeId::<ObjectA>::new(2));

    let values: Vec<u64> = ids
        .into_iter()
        .map(|id| id.value())
        .collect();

    assert_eq!(values, vec![1, 2, 3]);
}

#[test]
fn runtime_id_supports_different_object_kinds() {
    let a = RuntimeId::<ObjectA>::new(42);
    let b = RuntimeId::<ObjectB>::new(42);

    assert_eq!(a.value(), b.value());
}

#[test]
fn runtime_id_has_no_type_marker_memory_overhead() {
    assert_eq!(
        size_of::<RuntimeId<ObjectA>>(),
        size_of::<u64>()
    );

    assert_eq!(
        size_of::<RuntimeId<ObjectB>>(),
        size_of::<u64>()
    );
}

#[test]
fn runtime_id_supports_debug_formatting() {
    let id = RuntimeId::<ObjectA>::new(42);

    assert_eq!(format!("{:?}", id), "RuntimeId(42)");
}

//-----------------------------------------------------
// IdAllocator
//-----------------------------------------------------

#[test]
fn allocator_starts_at_zero() {
    let mut allocator = IdAllocator::<ObjectA>::new();

    assert_eq!(
        allocator.allocate(),
        Some(RuntimeId::new(0))
    );
}

#[test]
fn allocator_produces_sequential_ids() {
    let mut allocator = IdAllocator::<ObjectA>::new();

    assert_eq!(allocator.allocate(), Some(RuntimeId::new(0)));
    assert_eq!(allocator.allocate(), Some(RuntimeId::new(1)));
    assert_eq!(allocator.allocate(), Some(RuntimeId::new(2)));
}

#[test]
fn allocator_produces_unique_ids() {
    let mut allocator = IdAllocator::<ObjectA>::new();
    let mut ids = HashSet::new();

    for _ in 0..10_000 {
        assert!(ids.insert(allocator.allocate().unwrap()));
    }

    assert_eq!(ids.len(), 10_000);
}

#[test]
fn allocator_is_deterministic() {
    let mut a = IdAllocator::<ObjectA>::new();
    let mut b = IdAllocator::<ObjectA>::new();

    for _ in 0..100 {
        assert_eq!(a.allocate(), b.allocate());
    }
}

#[test]
fn allocators_of_same_kind_have_independent_state() {
    let mut a = IdAllocator::<ObjectA>::new();
    let mut b = IdAllocator::<ObjectA>::new();

    assert_eq!(a.allocate(), Some(RuntimeId::new(0)));
    assert_eq!(a.allocate(), Some(RuntimeId::new(1)));

    assert_eq!(b.allocate(), Some(RuntimeId::new(0)));

    assert_eq!(a.allocate(), Some(RuntimeId::new(2)));
    assert_eq!(b.allocate(), Some(RuntimeId::new(1)));
}

#[test]
fn allocators_support_different_object_kinds() {
    let mut a = IdAllocator::<ObjectA>::new();
    let mut b = IdAllocator::<ObjectB>::new();

    let id_a: RuntimeId<ObjectA> = a.allocate().unwrap();
    let id_b: RuntimeId<ObjectB> = b.allocate().unwrap();

    assert_eq!(id_a.value(), 0);
    assert_eq!(id_b.value(), 0);
}

#[test]
fn default_allocator_starts_at_zero() {
    let mut allocator = IdAllocator::<ObjectA>::default();

    assert_eq!(
        allocator.allocate(),
        Some(RuntimeId::new(0))
    );
}

#[test]
fn allocator_supports_debug_without_object_debug() {
    let allocator = IdAllocator::<ObjectA>::new();

    assert_eq!(
        format!("{:?}", allocator),
        "IdAllocator { next: Some(0) }"
    );
}