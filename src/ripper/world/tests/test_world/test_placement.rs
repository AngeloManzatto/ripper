//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;
use crate::ripper::content::ids::EntityDefId;
use crate::ripper::content::Registry;
use crate::ripper::content::RegistryDefs;
use crate::ripper::core::position::Position;
use crate::ripper::test_support::base_registry;
use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::LevelId;
use crate::ripper::world::level::Level;
use crate::ripper::world::world::PlacementError;
use crate::ripper::world::world::World;

use super::fixture::{
    world_with_placement_test_level,
    world_with_entity_definition,
};

//-----------------------------------------------------
// Placement level validation
//-----------------------------------------------------

#[test]
fn existing_level_is_valid_for_placement() {
    let registry = Arc::new(base_registry());

    let mut world = World::new(Arc::clone(&registry));

    let level = Level::from_layout(
        "#.",
        registry,
    ).unwrap();

    let id = world.add_level(level).unwrap();

    let validated = world
        .validate_placement_level(id)
        .unwrap();

    assert_eq!(validated.terrain().width(), 2);
}

#[test]
fn unknown_level_is_invalid_for_placement() {
    let registry = Arc::new(base_registry());

    let mut world = World::new(Arc::clone(&registry));

    let level = Level::from_layout(
        "#.",
        registry,
    ).unwrap();

    let id = world.add_level(level).unwrap();

    let unknown = LevelId::new(
        id.namespace(),
        99,
    );

    assert_eq!(
        world.validate_placement_level(unknown)
            .unwrap_err(),
        PlacementError::UnknownLevel(unknown),
    );

    assert_eq!(world.level_count(), 1);
}

#[test]
fn foreign_level_is_invalid_for_placement() {
    let registry = Arc::new(base_registry());

    let mut a = World::new(Arc::clone(&registry));
    let mut b = World::new(Arc::clone(&registry));

    let first = Level::from_layout(
        "#.",
        Arc::clone(&registry),
    ).unwrap();

    let second = Level::from_layout(
        "...",
        registry,
    ).unwrap();

    let id_a = a.add_level(first).unwrap();
    let id_b = b.add_level(second).unwrap();

    assert_eq!(id_a.value(), id_b.value());

    assert_eq!(
        a.validate_placement_level(id_b)
            .unwrap_err(),
        PlacementError::UnknownLevel(id_b),
    );

    assert_eq!(
        b.validate_placement_level(id_a)
            .unwrap_err(),
        PlacementError::UnknownLevel(id_a),
    );
}

//-----------------------------------------------------
// Position boundary validation
//-----------------------------------------------------

#[test]
fn positions_inside_level_are_valid() {
    let (world, level_id) =
        world_with_placement_test_level();

    let positions = [
        Position::new(0, 0),
        Position::new(0, 2),
        Position::new(1, 0),
        Position::new(1, 2),
    ];

    for position in positions {
        let location = Location::new(level_id, position);

        assert!(world.validate_location(location).is_ok());
    }
}

#[test]
fn position_beyond_level_height_is_invalid() {
    let (world, level_id) =
        world_with_placement_test_level();

    let position = Position::new(2, 0);
    let location = Location::new(level_id, position);

    assert_eq!(
        world.validate_location(location),
        Err(PlacementError::PositionOutOfBounds {
            level_id,
            position,
        }),
    );
}

#[test]
fn position_beyond_level_width_is_invalid() {
    let (world, level_id) =
        world_with_placement_test_level();

    let position = Position::new(0, 3);
    let location = Location::new(level_id, position);

    assert_eq!(
        world.validate_location(location),
        Err(PlacementError::PositionOutOfBounds {
            level_id,
            position,
        }),
    );
}

#[test]
fn extreme_coordinates_are_safely_rejected() {
    let (world, level_id) =
        world_with_placement_test_level();

    let position = Position::new(
        usize::MAX,
        usize::MAX,
    );

    let location = Location::new(level_id, position);

    assert_eq!(
        world.validate_location(location),
        Err(PlacementError::PositionOutOfBounds {
            level_id,
            position,
        }),
    );
}

#[test]
fn location_with_unknown_level_is_invalid() {
    let (world, level_id) =
        world_with_placement_test_level();

    let unknown = LevelId::new(
        level_id.namespace(),
        99,
    );

    let location = Location::new(
        unknown,
        Position::new(0, 0),
    );

    assert_eq!(
        world.validate_location(location),
        Err(PlacementError::UnknownLevel(unknown)),
    );
}

//-----------------------------------------------------
// Entity definition validation
//-----------------------------------------------------

#[test]
fn world_accepts_an_existing_entity_definition() {
    let world = world_with_entity_definition();

    assert_eq!(
        world.validate_entity_definition(EntityDefId::new(0)),
        Ok(())
    );
}

#[test]
fn world_rejects_an_unknown_entity_definition() {
    let world = world_with_entity_definition();
    let def_id = EntityDefId::new(1);

    assert_eq!(
        world.validate_entity_definition(def_id),
        Err(PlacementError::UnknownEntityDefinition(def_id))
    );
}

#[test]
fn world_rejects_entity_definition_in_empty_registry() {
    let registry = Arc::new(Registry::new(RegistryDefs::default()));
    let world = World::new(registry);
    let def_id = EntityDefId::new(0);

    assert_eq!(
        world.validate_entity_definition(def_id),
        Err(PlacementError::UnknownEntityDefinition(def_id))
    );
}
