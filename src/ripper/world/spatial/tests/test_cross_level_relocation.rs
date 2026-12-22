//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::position::Position;

use crate::ripper::world::components::location::Location;

use crate::ripper::world::world::{
    LevelRemoveError,
    PlacementError,
    RelocationError,
};

use crate::ripper::world::spatial::index::
    build_solid_index;

use super::fixture::{
    overlap_test_world,
    spawn_overlap_entity,
};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn relocation_transfers_entity_between_levels() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let origin = Location::new(
        level_a,
        Position::new(1, 0),
    );

    let entity = spawn_overlap_entity(
        &mut world,
        level_a,
        origin.position(),
        "test:solid",
    );

    let destination = Location::new(
        level_b,
        Position::new(0, 2),
    );

    let previous = world
        .relocate_entity(entity, destination)
        .unwrap();

    assert_eq!(previous, origin);

    assert!(world.get_entity(entity).is_some());
    assert_eq!(world.entity_count(), 1);

    assert_eq!(
        world.get_component::<Location>(entity),
        Some(&destination)
    );

    assert_eq!(
        world.entities_on_level(level_a).count(),
        0
    );

    assert_eq!(
        world.entities_on_level(level_b).count(),
        1
    );

    let (indexed_level, cells) = world
        .solid_index()
        .footprint_of(entity)
        .unwrap();

    assert_eq!(indexed_level, level_b);

    assert_eq!(
        cells,
        &[
            Position::new(0, 2),
            Position::new(0, 3),
        ]
    );

    for position in [
        Position::new(1, 0),
        Position::new(1, 1),
    ] {
        assert!(
            world.solid_index()
                .entities_at(level_a, position)
                .next()
                .is_none()
        );
    }

    assert_eq!(
        world.solid_index(),
        &build_solid_index(&world).unwrap()
    );
}

#[test]
fn cross_level_relocation_preserves_shared_occupants() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let position = Position::new(0, 0);

    let mover = spawn_overlap_entity(
        &mut world,
        level_a,
        position,
        "test:solid",
    );

    let resident_a = spawn_overlap_entity(
        &mut world,
        level_a,
        position,
        "test:solid",
    );

    let resident_b = spawn_overlap_entity(
        &mut world,
        level_b,
        position,
        "test:solid",
    );

    world.relocate_entity(
        mover,
        Location::new(level_b, position),
    )
    .unwrap();

    let occupants_a: Vec<_> = world
        .solid_index()
        .entities_at(level_a, position)
        .collect();

    let occupants_b: Vec<_> = world
        .solid_index()
        .entities_at(level_b, position)
        .collect();

    assert_eq!(occupants_a, vec![resident_a]);

    assert_eq!(occupants_b.len(), 2);
    assert!(occupants_b.contains(&mover));
    assert!(occupants_b.contains(&resident_b));

    assert_eq!(
        world.solid_index(),
        &build_solid_index(&world).unwrap()
    );
}

#[test]
fn cross_level_relocation_transfers_non_solid_entity() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level_a,
        Position::new(0, 0),
        "test:plate",
    );

    let destination = Location::new(
        level_b,
        Position::new(2, 3),
    );

    world.relocate_entity(entity, destination).unwrap();

    assert_eq!(
        world.get_component::<Location>(entity),
        Some(&destination)
    );

    let (indexed_level, cells) = world
        .solid_index()
        .footprint_of(entity)
        .unwrap();

    assert_eq!(indexed_level, level_b);
    assert!(cells.is_empty());

    assert_eq!(world.solid_index().entity_count(), 1);
    assert_eq!(world.solid_index().occupied_cell_count(), 0);

    assert_eq!(
        world.solid_index(),
        &build_solid_index(&world).unwrap()
    );
}

#[test]
fn relocation_allows_removal_of_vacated_level() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level_a,
        Position::new(0, 0),
        "test:solid",
    );

    world.relocate_entity(
        entity,
        Location::new(level_b, Position::new(0, 0)),
    )
    .unwrap();

    assert!(world.remove_level(level_a).is_ok());

    assert!(world.get_level(level_a).is_none());
    assert!(world.get_entity(entity).is_some());

    assert!(matches!(
        world.remove_level(level_b),
        Err(LevelRemoveError::OccupiedLevel(id))
            if id == level_b
    ));

    assert_eq!(world.level_count(), 1);
    assert_eq!(world.entity_count(), 1);

    assert_eq!(
        world.solid_index(),
        &build_solid_index(&world).unwrap()
    );
}

#[test]
fn invalid_cross_level_relocation_preserves_origin() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let origin = Location::new(
        level_a,
        Position::new(0, 0),
    );

    let entity = spawn_overlap_entity(
        &mut world,
        level_a,
        origin.position(),
        "test:solid",
    );

    let before = build_solid_index(&world).unwrap();

    let result = world.relocate_entity(
        entity,
        Location::new(level_b, Position::new(0, 3)),
    );

    assert!(matches!(
        result,
        Err(
            RelocationError::InvalidPlacement(
                PlacementError::FootprintOutOfBounds {
                    level_id,
                    position,
                }
            )
        ) if level_id == level_b
            && position == Position::new(0, 4)
    ));

    assert_eq!(
        world.get_component::<Location>(entity),
        Some(&origin)
    );

    assert_eq!(
        world.entities_on_level(level_a).count(),
        1
    );

    assert_eq!(
        world.entities_on_level(level_b).count(),
        0
    );

    assert_eq!(world.solid_index(), &before);

    assert_eq!(
        build_solid_index(&world).unwrap(),
        before
    );
}

