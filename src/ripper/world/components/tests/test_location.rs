//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::Position;

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::LevelId;

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn level_id() -> LevelId {
    let mut authority = NamespaceAuthority::new();
    let namespace = authority.allocate().unwrap().id();

    LevelId::new(namespace, 0)
}

//-----------------------------------------------------
// Location tests
//-----------------------------------------------------

#[test]
fn location_preserves_level_and_position() {
    let level = level_id();
    let position = Position::new(3, 5);

    let location = Location::new(level, position);

    assert_eq!(location.level_id(), level);
    assert_eq!(location.position(), position);
}

#[test]
fn identical_locations_are_equal() {
    let level = level_id();

    let a = Location::new(level, Position::new(3, 5));
    let b = Location::new(level, Position::new(3, 5));

    assert_eq!(a, b);
}

#[test]
fn locations_in_different_levels_are_distinct() {
    let level_a = level_id();
    let level_b = LevelId::new(level_a.namespace(), 1);

    let position = Position::new(3, 5);

    let a = Location::new(level_a, position);
    let b = Location::new(level_b, position);

    assert_ne!(a, b);
}

#[test]
fn locations_with_different_positions_are_distinct() {
    let level = level_id();

    let a = Location::new(level, Position::new(3, 5));
    let b = Location::new(level, Position::new(3, 6));

    assert_ne!(a, b);
}
