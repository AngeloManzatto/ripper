//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::{
    NamespaceAuthority,
    NamespaceToken,
};

use crate::ripper::content::ids::EntityDefId;

use crate::ripper::world::entity::Entity;
use crate::ripper::world::ids::EntityId;
use crate::ripper::world::entity_store::EntityStore;

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn namespace_token() -> NamespaceToken {
    NamespaceAuthority::new().allocate().unwrap()
}

//-----------------------------------------------------
// EntityStore
//-----------------------------------------------------

#[test]
fn entity_store_starts_empty() {
    let store = EntityStore::new(namespace_token());

    assert!(store.is_empty());
    assert_eq!(store.len(), 0);
}

#[test]
fn entity_insertion_returns_entity_identity() {
    let mut store = EntityStore::new(namespace_token());

    let entity = Entity::new(EntityDefId::new(0));

    let id: EntityId = store.insert(entity).unwrap();

    assert_eq!(id.value(), 0);
    assert!(store.contains(id));
}

#[test]
fn entity_store_preserves_entity_definition() {
    let mut store = EntityStore::new(namespace_token());

    let def_id = EntityDefId::new(7);

    let id = store
        .insert(Entity::new(def_id))
        .unwrap();

    let entity = store.get(id).unwrap();

    assert_eq!(entity.def_id(), def_id);
}

#[test]
fn entities_sharing_definition_have_distinct_identities() {
    let mut store = EntityStore::new(namespace_token());

    let def_id = EntityDefId::new(7);

    let a = store
        .insert(Entity::new(def_id))
        .unwrap();

    let b = store
        .insert(Entity::new(def_id))
        .unwrap();

    assert_ne!(a, b);

    assert_eq!(store.get(a).unwrap().def_id(), def_id);
    assert_eq!(store.get(b).unwrap().def_id(), def_id);

    assert_eq!(store.len(), 2);
}

#[test]
fn entity_removal_retires_identity() {
    let mut store = EntityStore::new(namespace_token());

    let def_id = EntityDefId::new(7);
    let entity = Entity::new(def_id);

    let old_id = store.insert(entity).unwrap();

    let removed = store.remove(old_id).unwrap();

    assert!(!store.contains(old_id));
    assert_eq!(removed.def_id(), def_id);

    let new_id = store.insert(removed).unwrap();

    assert_ne!(old_id, new_id);
    assert!(store.get(old_id).is_none());
    assert!(store.get(new_id).is_some());

    assert_eq!(
        store.get(new_id).unwrap().def_id(),
        def_id,
    );
}

#[test]
fn entity_iteration_preserves_identity_and_definition() {
    let mut store = EntityStore::new(namespace_token());

    let a = store
        .insert(Entity::new(EntityDefId::new(1)))
        .unwrap();

    let b = store
        .insert(Entity::new(EntityDefId::new(2)))
        .unwrap();

    let actual: Vec<_> = store
        .iter()
        .map(|(id, entity)| {
            (id, entity.def_id())
        })
        .collect();

    assert_eq!(
        actual,
        vec![
            (a, EntityDefId::new(1)),
            (b, EntityDefId::new(2)),
        ]
    );
}

#[test]
fn entity_stores_reject_foreign_entity_identities() {
    let mut authority = NamespaceAuthority::new();

    let mut a = EntityStore::new(
        authority.allocate().unwrap()
    );

    let mut b = EntityStore::new(
        authority.allocate().unwrap()
    );

    let goblin = a
        .insert(Entity::new(EntityDefId::new(1)))
        .unwrap();

    let dragon = b
        .insert(Entity::new(EntityDefId::new(2)))
        .unwrap();

    assert_eq!(goblin.value(), dragon.value());
    assert_ne!(goblin, dragon);

    assert!(!b.contains(goblin));
    assert!(b.get(goblin).is_none());
    assert!(b.get_mut(goblin).is_none());
    assert!(b.remove(goblin).is_none());

    assert_eq!(
        a.get(goblin).unwrap().def_id(),
        EntityDefId::new(1),
    );

    assert_eq!(
        b.get(dragon).unwrap().def_id(),
        EntityDefId::new(2),
    );

    assert_eq!(a.len(), 1);
    assert_eq!(b.len(), 1);
}