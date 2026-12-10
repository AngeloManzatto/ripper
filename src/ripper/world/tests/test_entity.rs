//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;
use crate::ripper::world::entity::Entity;

//-----------------------------------------------------
// Entity
//-----------------------------------------------------

#[test]
fn entity_preserves_definition_id() {
    let def_id = EntityDefId::new(7);
    let position = Position::new(3, 5);

    let entity = Entity::new(def_id, position);

    assert_eq!(entity.def_id(), def_id);
}

#[test]
fn entity_preserves_position() {
    let position = Position::new(3, 5);

    let entity = Entity::new(
        EntityDefId::new(0),
        position,
    );

    assert_eq!(entity.position(), position);
}

#[test]
fn entities_can_share_the_same_definition() {
    let def_id = EntityDefId::new(7);

    let a = Entity::new(
        def_id,
        Position::new(3, 5),
    );

    let b = Entity::new(
        def_id,
        Position::new(8, 9),
    );

    assert_eq!(a.def_id(), b.def_id());
    assert_ne!(a.position(), b.position());
}

#[test]
fn entities_can_have_different_definitions() {
    let position = Position::new(3, 5);

    let a = Entity::new(
        EntityDefId::new(1),
        position,
    );

    let b = Entity::new(
        EntityDefId::new(2),
        position,
    );

    assert_ne!(a.def_id(), b.def_id());
}

#[test]
fn entity_can_be_created_at_origin() {
    let entity = Entity::new(
        EntityDefId::new(0),
        Position::new(0, 0),
    );

    assert_eq!(
        entity.position(),
        Position::new(0, 0)
    );
}

#[test]
fn entity_supports_large_coordinates() {
    let position = Position::new(127, 127);

    let entity = Entity::new(
        EntityDefId::new(0),
        position,
    );

    assert_eq!(entity.position(), position);
}