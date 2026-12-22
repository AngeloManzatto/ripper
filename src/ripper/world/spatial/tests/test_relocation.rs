//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::position::Position;

use crate::ripper::world::components::location::Location;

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
fn relocation_updates_location_and_spatial_index() {
    let (mut world, level, _) = overlap_test_world();

    let origin = Location::new(
        level,
        Position::new(1, 0),
    );

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        origin.position(),
        "test:solid",
    );

    let destination = Location::new(
        level,
        Position::new(1, 1),
    );

    let previous = world
        .relocate_entity(entity, destination)
        .unwrap();

    assert_eq!(previous, origin);

    assert_eq!(
        world.get_component::<Location>(entity),
        Some(&destination)
    );

    assert!(world.get_entity(entity).is_some());
    assert_eq!(world.entity_count(), 1);
    assert_eq!(world.location_count(), 1);

    let (indexed_level, cells) = world
        .solid_index()
        .footprint_of(entity)
        .unwrap();

    assert_eq!(indexed_level, level);

    assert_eq!(
        cells,
        &[
            Position::new(1, 1),
            Position::new(1, 2),
        ]
    );

    assert!(
        world.solid_index()
            .entities_at(level, Position::new(1, 0))
            .next()
            .is_none()
    );

    assert_eq!(
        world.solid_index(),
        &build_solid_index(&world).unwrap()
    );
}

#[test]
fn relocation_updates_non_solid_entity() {
    let (mut world, level, _) = overlap_test_world();

    let origin = Location::new(
        level,
        Position::new(0, 0),
    );

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        origin.position(),
        "test:plate",
    );

    let destination = Location::new(
        level,
        Position::new(2, 3),
    );

    let previous = world
        .relocate_entity(entity, destination)
        .unwrap();

    assert_eq!(previous, origin);

    assert_eq!(
        world.get_component::<Location>(entity),
        Some(&destination)
    );

    let (indexed_level, cells) = world
        .solid_index()
        .footprint_of(entity)
        .unwrap();

    assert_eq!(indexed_level, level);
    assert!(cells.is_empty());

    assert_eq!(world.solid_index().entity_count(), 1);
    assert_eq!(world.solid_index().occupied_cell_count(), 0);

    assert_eq!(
        world.solid_index(),
        &build_solid_index(&world).unwrap()
    );
}

#[test]
fn relocation_allows_solid_entity_overlap() {
    let (mut world, level, _) = overlap_test_world();

    let mover = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    let obstacle = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 2),
        "test:solid",
    );

    let destination = Location::new(
        level,
        Position::new(0, 1),
    );

    world.relocate_entity(mover, destination).unwrap();

    let occupants: Vec<_> = world
        .solid_index()
        .entities_at(level, Position::new(0, 2))
        .collect();

    assert_eq!(occupants.len(), 2);
    assert!(occupants.contains(&mover));
    assert!(occupants.contains(&obstacle));

    assert_eq!(
        world.get_component::<Location>(mover),
        Some(&destination)
    );

    assert_eq!(
        world.solid_index(),
        &build_solid_index(&world).unwrap()
    );
}

