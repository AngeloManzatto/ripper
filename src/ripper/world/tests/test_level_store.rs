//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::core::namespace::NamespaceAuthority;

use crate::ripper::world::ids::LevelId;
use crate::ripper::world::level::Level;
use crate::ripper::world::level_store::LevelStore;

use crate::ripper::test_support::base_registry;

//-----------------------------------------------------
// LevelStore tests
//-----------------------------------------------------

#[test]
fn level_store_starts_empty() {
    let mut authority = NamespaceAuthority::new();
    let token = authority.allocate().unwrap();

    let store = LevelStore::new(token);

    assert!(store.is_empty());
    assert_eq!(store.len(), 0);
}

#[test]
fn level_insertion_returns_level_identity() {
    let mut authority = NamespaceAuthority::new();
    let token = authority.allocate().unwrap();

    let mut store = LevelStore::new(token);

    let registry = Arc::new(base_registry());

    let level = Level::from_layout(
        "#.",
        registry,
    ).unwrap();

    let id: LevelId = store.insert(level).unwrap();

    assert_eq!(id.value(), 0);
    assert_eq!(id.namespace(), store.namespace());
    assert!(store.contains(id));
    assert_eq!(store.len(), 1);

    let stored_level = store.get(id).unwrap();

    assert_eq!(stored_level.terrain().width(), 2);
}

#[test]
fn different_levels_have_independent_identities() {
    let mut authority = NamespaceAuthority::new();
    let token = authority.allocate().unwrap();

    let mut store = LevelStore::new(token);

    let registry = Arc::new(base_registry());

    let first = Level::from_layout(
        "#.",
        Arc::clone(&registry),
    ).unwrap();

    let second = Level::from_layout(
        "...",
        Arc::clone(&registry),
    ).unwrap();

    let a: LevelId = store.insert(first).unwrap();
    let b: LevelId = store.insert(second).unwrap();

    assert_ne!(a, b);

    assert_eq!(a.namespace(), b.namespace());

    assert_eq!(a.value(), 0);
    assert_eq!(b.value(), 1);

    assert_eq!(store.get(a).unwrap().terrain().width(), 2);
    assert_eq!(store.get(b).unwrap().terrain().width(), 3);

    assert_eq!(store.len(), 2);
}