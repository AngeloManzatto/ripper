//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::{
    NamespaceAuthority,
    NamespaceToken,
};

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;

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

    let entity = Entity::new(
        EntityDefId::new(0),
        Position::new(3, 5),
    );

    let id: EntityId = store.insert(entity).unwrap();

    assert_eq!(id.value(), 0);
    assert!(store.contains(id));
}

#[test]
fn entity_store_preserves_entity_state() {
    let mut store = EntityStore::new(namespace_token());

    let def_id = EntityDefId::new(7);
    let position = Position::new(3, 5);

    let id = store
        .insert(Entity::new(def_id, position))
        .unwrap();

    let entity = store.get(id).unwrap();

    assert_eq!(entity.def_id(), def_id);
    assert_eq!(entity.position(), position);
}

#[test]
fn entities_sharing_definition_have_distinct_identities() {
    let mut store = EntityStore::new(namespace_token());

    let def_id = EntityDefId::new(7);

    let a = store
        .insert(Entity::new(
            def_id,
            Position::new(3, 5),
        ))
        .unwrap();

    let b = store
        .insert(Entity::new(
            def_id,
            Position::new(8, 9),
        ))
        .unwrap();

    assert_ne!(a, b);

    assert_eq!(
        store.get(a).unwrap().def_id(),
        store.get(b).unwrap().def_id(),
    );

    assert_eq!(store.len(), 2);
}

#[test]
fn identical_entity_states_have_distinct_identities() {
    let mut store = EntityStore::new(namespace_token());

    let def_id = EntityDefId::new(7);
    let position = Position::new(3, 5);

    let a = store
        .insert(Entity::new(def_id, position))
        .unwrap();

    let b = store
        .insert(Entity::new(def_id, position))
        .unwrap();

    assert_ne!(a, b);
    assert_eq!(store.len(), 2);
}

#[test]
fn entity_removal_retires_identity() {
    let mut store = EntityStore::new(namespace_token());

    let entity = Entity::new(
        EntityDefId::new(7),
        Position::new(3, 5),
    );

    let old_id = store.insert(entity).unwrap();

    let removed = store.remove(old_id).unwrap();

    assert!(!store.contains(old_id));

    let new_id = store.insert(removed).unwrap();

    assert_ne!(old_id, new_id);
    assert!(store.get(old_id).is_none());
    assert!(store.get(new_id).is_some());
}

#[test]
fn entity_iteration_preserves_identity_and_state() {
    let mut store = EntityStore::new(namespace_token());

    let a = store
        .insert(Entity::new(
            EntityDefId::new(1),
            Position::new(3, 5),
        ))
        .unwrap();

    let b = store
        .insert(Entity::new(
            EntityDefId::new(2),
            Position::new(8, 9),
        ))
        .unwrap();

    let actual: Vec<_> = store
        .iter()
        .map(|(id, entity)| {
            (id, entity.def_id(), entity.position())
        })
        .collect();

    assert_eq!(
        actual,
        vec![
            (
                a,
                EntityDefId::new(1),
                Position::new(3, 5),
            ),
            (
                b,
                EntityDefId::new(2),
                Position::new(8, 9),
            ),
        ]
    );
}

#[test]
fn entity_stores_reject_foreign_entity_identities() {
    let mut authority = NamespaceAuthority::new();
    let mut a = EntityStore::new(authority.allocate().unwrap());
    let mut b = EntityStore::new(authority.allocate().unwrap());

    let goblin = a.insert(Entity::new(
        EntityDefId::new(1),
        Position::new(3, 5),
    )).unwrap();
    let dragon = b.insert(Entity::new(
        EntityDefId::new(2),
        Position::new(8, 9),
    )).unwrap();

    assert_eq!(goblin.value(), dragon.value());
    assert_ne!(goblin, dragon);
    assert!(!b.contains(goblin));
    assert!(b.get(goblin).is_none());
    assert!(b.get_mut(goblin).is_none());
    assert!(b.remove(goblin).is_none());

    assert_eq!(a.get(goblin).unwrap().position(), Position::new(3, 5));
    assert_eq!(b.get(dragon).unwrap().position(), Position::new(8, 9));
    assert_eq!(a.len(), 1);
    assert_eq!(b.len(), 1);
}
