//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;

use crate::ripper::world::components::location::Location;
use crate::ripper::world::world::PlacementError;

use crate::ripper::world::spatial::placement::
    resolve_placement_footprint;

use super::fixture::overlap_test_world;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn placement_resolves_valid_solid_footprint() {
    let (world, level, _) = overlap_test_world();

    let def_id = world.registry()
        .id_of::<EntityDef>("test:solid")
        .unwrap();

    let location = Location::new(
        level,
        Position::new(1, 1),
    );

    let cells = resolve_placement_footprint(
        &world,
        def_id,
        location,
    )
    .unwrap();

    assert_eq!(
        cells,
        vec![
            Position::new(1, 1),
            Position::new(1, 2),
        ]
    );

    assert_eq!(world.entity_count(), 0);
    assert_eq!(world.solid_index().entity_count(), 0);
}

#[test]
fn placement_rejects_footprint_outside_level() {
    let (world, level, _) = overlap_test_world();

    let def_id = world.registry()
        .id_of::<EntityDef>("test:solid")
        .unwrap();

    let location = Location::new(
        level,
        Position::new(0, 3),
    );

    assert_eq!(
        resolve_placement_footprint(
            &world,
            def_id,
            location,
        ),
        Err(PlacementError::FootprintOutOfBounds {
            level_id: level,
            position: Position::new(0, 4),
        })
    );
}

#[test]
fn placement_accepts_non_solid_entity() {
    let (world, level, _) = overlap_test_world();

    let def_id = world.registry()
        .id_of::<EntityDef>("test:plate")
        .unwrap();

    let location = Location::new(
        level,
        Position::new(2, 3),
    );

    let cells = resolve_placement_footprint(
        &world,
        def_id,
        location,
    )
    .unwrap();

    assert!(cells.is_empty());
}

#[test]
fn placement_rejects_invalid_anchor() {
    let (world, level, _) = overlap_test_world();

    let def_id = world.registry()
        .id_of::<EntityDef>("test:solid")
        .unwrap();

    let position = Position::new(0, 4);
    let location = Location::new(level, position);

    assert_eq!(
        resolve_placement_footprint(
            &world,
            def_id,
            location,
        ),
        Err(PlacementError::PositionOutOfBounds {
            level_id: level,
            position,
        })
    );
}

#[test]
fn placement_rejects_unknown_definition() {
    let (world, level, _) = overlap_test_world();

    let def_id = EntityDefId::new(99);

    let location = Location::new(
        level,
        Position::new(0, 0),
    );

    assert_eq!(
        resolve_placement_footprint(
            &world,
            def_id,
            location,
        ),
        Err(
            PlacementError::UnknownEntityDefinition(def_id)
        )
    );
}

#[test]
fn placement_rejects_foreign_level() {
    let (world, _, _) = overlap_test_world();

    let (_foreign_world, foreign_level, _) =
        overlap_test_world();

    let def_id = world.registry()
        .id_of::<EntityDef>("test:solid")
        .unwrap();

    let location = Location::new(
        foreign_level,
        Position::new(0, 0),
    );

    assert_eq!(
        resolve_placement_footprint(
            &world,
            def_id,
            location,
        ),
        Err(PlacementError::UnknownLevel(foreign_level))
    );
}