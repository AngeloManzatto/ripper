//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::world::entity::Entity;

//-----------------------------------------------------
// Entity
//-----------------------------------------------------

#[test]
fn entity_preserves_definition_id() {
    let def_id = EntityDefId::new(7);

    let entity = Entity::new(def_id);

    assert_eq!(entity.def_id(), def_id);
}

#[test]
fn entities_can_share_the_same_definition() {
    let def_id = EntityDefId::new(7);

    let a = Entity::new(def_id);
    let b = Entity::new(def_id);

    assert_eq!(a.def_id(), b.def_id());
}

#[test]
fn entities_can_have_different_definitions() {
    let a = Entity::new(EntityDefId::new(1));
    let b = Entity::new(EntityDefId::new(2));

    assert_ne!(a.def_id(), b.def_id());
}

#[test]
fn entity_supports_zero_definition_id() {
    let def_id = EntityDefId::new(0);

    let entity = Entity::new(def_id);

    assert_eq!(entity.def_id(), def_id);
}

#[test]
fn entity_supports_maximum_definition_id() {
    let def_id = EntityDefId::new(u16::MAX);

    let entity = Entity::new(def_id);

    assert_eq!(entity.def_id(), def_id);
}
