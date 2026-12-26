//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::Position;

use crate::ripper::world::ids::{
    EntityId,
    LevelId,
};

use crate::ripper::world::components::location::Location;

use crate::ripper::world::change::{
    RelocationChange,
    WorldChange,
};

//-----------------------------------------------------
// Test helper
//-----------------------------------------------------

fn test_locations() -> (EntityId, Location, Location) {
    let mut authority = NamespaceAuthority::new();

    let entity = EntityId::new(
        authority.allocate().unwrap().id(),
        0,
    );

    let level = LevelId::new(
        authority.allocate().unwrap().id(),
        0,
    );

    let origin = Location::new(
        level,
        Position::new(5, 5),
    );

    let destination = Location::new(
        level,
        Position::new(5, 6),
    );

    (entity, origin, destination)
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn relocation_change_preserves_entity_and_locations() {
    let (entity, origin, destination) =
        test_locations();

    let change = RelocationChange::new(
        entity,
        origin,
        destination,
    )
    .unwrap();

    assert_eq!(change.entity_id(), entity);
    assert_eq!(change.origin(), origin);
    assert_eq!(change.destination(), destination);
}

#[test]
fn relocation_change_rejects_identical_locations() {
    let (entity, origin, _) = test_locations();

    assert_eq!(
        RelocationChange::new(
            entity,
            origin,
            origin,
        ),
        None
    );
}

#[test]
fn relocation_change_supports_cross_level_transitions() {
    let mut authority = NamespaceAuthority::new();

    let entity = EntityId::new(
        authority.allocate().unwrap().id(),
        0,
    );

    let namespace =
        authority.allocate().unwrap().id();

    let first_level = LevelId::new(namespace, 0);
    let second_level = LevelId::new(namespace, 1);

    let origin = Location::new(
        first_level,
        Position::new(5, 5),
    );

    let destination = Location::new(
        second_level,
        Position::new(5, 5),
    );

    let change = RelocationChange::new(
        entity,
        origin,
        destination,
    )
    .unwrap();

    assert_eq!(change.origin(), origin);
    assert_eq!(change.destination(), destination);
}

#[test]
fn world_change_preserves_relocation_information() {
    let (entity, origin, destination) =
        test_locations();

    let relocation = RelocationChange::new(
        entity,
        origin,
        destination,
    )
    .unwrap();

    let change = WorldChange::RelocateEntity(relocation);

    let WorldChange::RelocateEntity(recovered) = change;

    assert_eq!(recovered, relocation);
}