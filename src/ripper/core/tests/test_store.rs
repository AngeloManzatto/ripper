//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::store::Store;
use crate::ripper::core::runtime_id::RuntimeId;

//-----------------------------------------------------
// Test types
//-----------------------------------------------------

struct ObjectA;
struct ObjectB;

//-----------------------------------------------------
// Store
//-----------------------------------------------------

#[test]
fn new_store_has_zero_objects() {
    let store = Store::<ObjectA>::new();

    assert_eq!(store.len(), 0);
}

#[test]
fn new_store_is_empty() {
    let store = Store::<ObjectA>::new();

    assert!(store.is_empty());
}

#[test]
fn default_store_is_empty() {
    let store = Store::<ObjectA>::default();

    assert_eq!(store.len(), 0);
    assert!(store.is_empty());
}

#[test]
fn store_supports_different_object_kinds() {
    let a = Store::<ObjectA>::new();
    let b = Store::<ObjectB>::new();

    assert!(a.is_empty());
    assert!(b.is_empty());
}

#[test]
fn store_supports_objects_with_owned_resources() {
    let store = Store::<String>::new();

    assert!(store.is_empty());
}

//-----------------------------------------------------
// Store insertion
//-----------------------------------------------------

#[test]
fn insertion_allocates_first_identity() {
    let mut store = Store::<ObjectA>::new();

    let id = store.insert(ObjectA).ok().unwrap();

    assert_eq!(id.value(), 0);
}

#[test]
fn insertion_increases_store_length() {
    let mut store = Store::<ObjectA>::new();

    assert!(store.insert(ObjectA).is_ok());
    assert_eq!(store.len(), 1);

    assert!(store.insert(ObjectA).is_ok());
    assert_eq!(store.len(), 2);
}

#[test]
fn insertion_makes_store_non_empty() {
    let mut store = Store::<ObjectA>::new();

    assert!(store.is_empty());
    assert!(store.insert(ObjectA).is_ok());
    assert!(!store.is_empty());
}

#[test]
fn insertion_allocates_sequential_identities() {
    let mut store = Store::<ObjectA>::new();

    for expected in 0..100 {
        let id = store.insert(ObjectA).ok().unwrap();

        assert_eq!(id.value(), expected);
    }
}

#[test]
fn insertion_allocates_unique_identities() {
    let mut store = Store::<ObjectA>::new();
    let mut ids = std::collections::HashSet::new();

    for _ in 0..10_000 {
        let id = store.insert(ObjectA).ok().unwrap();

        assert!(ids.insert(id));
    }

    assert_eq!(store.len(), 10_000);
    assert_eq!(ids.len(), 10_000);
}

#[test]
fn insertion_supports_objects_with_owned_resources() {
    let mut store = Store::<String>::new();

    let object = String::from("Goblin");

    let id = store.insert(object).unwrap();

    assert_eq!(id.value(), 0);
    assert_eq!(store.len(), 1);
}

#[test]
fn stores_have_independent_identity_namespaces() {
    let mut a = Store::<ObjectA>::new();
    let mut b = Store::<ObjectA>::new();

    let id_a = a.insert(ObjectA).ok().unwrap();
    let id_b = b.insert(ObjectA).ok().unwrap();

    assert_eq!(id_a, id_b);
    assert_eq!(a.len(), 1);
    assert_eq!(b.len(), 1);
}

//-----------------------------------------------------
// Store access
//-----------------------------------------------------

#[test]
fn store_contains_inserted_identity() {
    let mut store = Store::<ObjectA>::new();

    let id = store.insert(ObjectA).ok().unwrap();

    assert!(store.contains(id));
}

#[test]
fn store_does_not_contain_unknown_identity() {
    let store = Store::<ObjectA>::new();

    assert!(!store.contains(RuntimeId::new(42)));
}

#[test]
fn store_returns_inserted_object() {
    let mut store = Store::<String>::new();

    let id = store.insert(String::from("Goblin")).unwrap();

    assert_eq!(store.get(id).unwrap(), "Goblin");
}

#[test]
fn store_returns_correct_object_for_each_identity() {
    let mut store = Store::<String>::new();

    let a = store.insert(String::from("Goblin")).unwrap();
    let b = store.insert(String::from("Dragon")).unwrap();

    assert_eq!(store.get(a).unwrap(), "Goblin");
    assert_eq!(store.get(b).unwrap(), "Dragon");
}

#[test]
fn store_get_returns_none_for_unknown_identity() {
    let store = Store::<ObjectA>::new();

    assert!(store.get(RuntimeId::new(42)).is_none());
}

#[test]
fn store_get_mut_returns_none_for_unknown_identity() {
    let mut store = Store::<ObjectA>::new();

    assert!(store.get_mut(RuntimeId::new(42)).is_none());
}

#[test]
fn store_supports_object_mutation() {
    let mut store = Store::<String>::new();

    let id = store.insert(String::from("Goblin")).unwrap();

    store.get_mut(id).unwrap().push_str(" King");

    assert_eq!(store.get(id).unwrap(), "Goblin King");
}

#[test]
fn object_mutation_preserves_identity_and_length() {
    let mut store = Store::<u32>::new();

    let id = store.insert(100).unwrap();

    *store.get_mut(id).unwrap() = 50;

    assert!(store.contains(id));
    assert_eq!(store.get(id), Some(&50));
    assert_eq!(store.len(), 1);
}

//-----------------------------------------------------
// Store iteration
//-----------------------------------------------------

#[test]
fn empty_store_has_no_iteration_items() {
    let store = Store::<ObjectA>::new();

    assert_eq!(store.iter().count(), 0);
}

#[test]
fn store_iteration_visits_every_object() {
    let mut store = Store::<ObjectA>::new();

    for _ in 0..100 {
        assert!(store.insert(ObjectA).is_ok());
    }

    assert_eq!(store.iter().count(), 100);
}

#[test]
fn store_iteration_follows_identity_order() {
    let mut store = Store::<ObjectA>::new();

    for _ in 0..100 {
        assert!(store.insert(ObjectA).is_ok());
    }

    let actual: Vec<u64> = store
        .iter()
        .map(|(id, _)| id.value())
        .collect();

    let expected: Vec<u64> = (0..100).collect();

    assert_eq!(actual, expected);
}

#[test]
fn store_iteration_preserves_identity_object_association() {
    let mut store = Store::<String>::new();

    let a = store.insert(String::from("Goblin")).unwrap();
    let b = store.insert(String::from("Dragon")).unwrap();

    let actual: Vec<_> = store
        .iter()
        .map(|(id, object)| (id, object.as_str()))
        .collect();

    assert_eq!(
        actual,
        vec![
            (a, "Goblin"),
            (b, "Dragon"),
        ]
    );
}

#[test]
fn store_supports_mutable_iteration() {
    let mut store = Store::<u32>::new();

    let a = store.insert(10).unwrap();
    let b = store.insert(20).unwrap();
    let c = store.insert(30).unwrap();

    for (_, object) in store.iter_mut() {
        *object += 5;
    }

    assert_eq!(store.get(a), Some(&15));
    assert_eq!(store.get(b), Some(&25));
    assert_eq!(store.get(c), Some(&35));
}

#[test]
fn mutable_iteration_follows_identity_order() {
    let mut store = Store::<u32>::new();

    for _ in 0..100 {
        store.insert(0).unwrap();
    }

    let actual: Vec<u64> = store
        .iter_mut()
        .map(|(id, _)| id.value())
        .collect();

    let expected: Vec<u64> = (0..100).collect();

    assert_eq!(actual, expected);
}

#[test]
fn empty_store_has_no_mutable_iteration_items() {
    let mut store = Store::<ObjectA>::new();

    assert_eq!(store.iter_mut().count(), 0);
}

//-----------------------------------------------------
// Store removal
//-----------------------------------------------------

#[test]
fn removal_returns_the_original_object() {
    let mut store = Store::<String>::new();

    let id = store.insert(String::from("Dragon")).unwrap();

    let removed = store.remove(id).unwrap();

    assert_eq!(removed, "Dragon");
}

#[test]
fn removal_decreases_store_length() {
    let mut store = Store::<ObjectA>::new();

    let a = store.insert(ObjectA).ok().unwrap();
    let _b = store.insert(ObjectA).ok().unwrap();

    assert_eq!(store.len(), 2);

    assert!(store.remove(a).is_some());

    assert_eq!(store.len(), 1);
}

#[test]
fn removing_last_object_makes_store_empty() {
    let mut store = Store::<ObjectA>::new();

    let id = store.insert(ObjectA).ok().unwrap();

    assert!(store.remove(id).is_some());

    assert!(store.is_empty());
    assert_eq!(store.len(), 0);
}

#[test]
fn removing_unknown_identity_returns_none() {
    let mut store = Store::<ObjectA>::new();

    assert!(store.remove(RuntimeId::new(42)).is_none());
}

#[test]
fn removing_unknown_identity_preserves_store() {
    let mut store = Store::<String>::new();

    let id = store.insert(String::from("Goblin")).unwrap();

    assert!(store.remove(RuntimeId::new(42)).is_none());

    assert_eq!(store.len(), 1);
    assert_eq!(store.get(id).unwrap(), "Goblin");
}

#[test]
fn removed_identity_is_no_longer_accessible() {
    let mut store = Store::<ObjectA>::new();

    let id = store.insert(ObjectA).ok().unwrap();

    assert!(store.remove(id).is_some());

    assert!(!store.contains(id));
    assert!(store.get(id).is_none());
    assert!(store.get_mut(id).is_none());
}

#[test]
fn removing_same_identity_twice_returns_none() {
    let mut store = Store::<ObjectA>::new();

    let id = store.insert(ObjectA).ok().unwrap();

    assert!(store.remove(id).is_some());
    assert!(store.remove(id).is_none());
}

#[test]
fn removal_preserves_other_objects() {
    let mut store = Store::<String>::new();

    let a = store.insert(String::from("Goblin")).unwrap();
    let b = store.insert(String::from("Dragon")).unwrap();
    let c = store.insert(String::from("Door")).unwrap();

    assert_eq!(store.remove(b).unwrap(), "Dragon");

    assert_eq!(store.get(a).unwrap(), "Goblin");
    assert_eq!(store.get(c).unwrap(), "Door");

    assert_eq!(store.len(), 2);
}

//-----------------------------------------------------
// Store identity lifetime
//-----------------------------------------------------

#[test]
fn removed_identity_is_never_reused() {
    let mut store = Store::<ObjectA>::new();

    let old_id = store.insert(ObjectA).ok().unwrap();

    assert!(store.remove(old_id).is_some());

    let new_id = store.insert(ObjectA).ok().unwrap();

    assert_ne!(old_id, new_id);

    assert_eq!(old_id.value(), 0);
    assert_eq!(new_id.value(), 1);

    assert!(!store.contains(old_id));
    assert!(store.contains(new_id));
}

#[test]
fn emptying_store_does_not_reset_allocator() {
    let mut store = Store::<ObjectA>::new();

    let a = store.insert(ObjectA).ok().unwrap();
    let b = store.insert(ObjectA).ok().unwrap();

    assert!(store.remove(a).is_some());
    assert!(store.remove(b).is_some());

    assert!(store.is_empty());

    let c = store.insert(ObjectA).ok().unwrap();

    assert_eq!(c.value(), 2);
}

#[test]
fn reinserting_removed_object_allocates_new_identity() {
    let mut store = Store::<String>::new();

    let old_id = store.insert(String::from("Dragon")).unwrap();

    let object = store.remove(old_id).unwrap();

    let new_id = store.insert(object).unwrap();

    assert_ne!(old_id, new_id);

    assert!(store.get(old_id).is_none());
    assert_eq!(store.get(new_id).unwrap(), "Dragon");
}

#[test]
fn failed_removal_does_not_consume_identity() {
    let mut store = Store::<ObjectA>::new();

    assert!(store.remove(RuntimeId::new(42)).is_none());

    let id = store.insert(ObjectA).ok().unwrap();

    assert_eq!(id.value(), 0);
}

#[test]
fn repeated_insertion_and_removal_never_reuses_ids() {
    let mut store = Store::<ObjectA>::new();
    let mut ids = std::collections::HashSet::new();

    for _ in 0..10_000 {
        let id = store.insert(ObjectA).ok().unwrap();

        assert!(ids.insert(id));
        assert!(store.remove(id).is_some());
    }

    assert!(store.is_empty());
    assert_eq!(ids.len(), 10_000);
}

//-----------------------------------------------------
// Store iteration after removal
//-----------------------------------------------------

#[test]
fn iteration_skips_removed_objects() {
    let mut store = Store::<u32>::new();

    let _a = store.insert(10).unwrap();
    let b = store.insert(20).unwrap();
    let _c = store.insert(30).unwrap();

    assert_eq!(store.remove(b), Some(20));

    let values: Vec<u32> = store
        .iter()
        .map(|(_, object)| *object)
        .collect();

    assert_eq!(values, vec![10, 30]);
}

#[test]
fn iteration_remains_ordered_after_removal_and_insertion() {
    let mut store = Store::<ObjectA>::new();

    let _a = store.insert(ObjectA).ok().unwrap();
    let b = store.insert(ObjectA).ok().unwrap();
    let _c = store.insert(ObjectA).ok().unwrap();

    assert!(store.remove(b).is_some());

    let _d = store.insert(ObjectA).ok().unwrap();

    let ids: Vec<u64> = store
        .iter()
        .map(|(id, _)| id.value())
        .collect();

    assert_eq!(ids, vec![0, 2, 3]);
}