//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::core::position::Position;

use crate::ripper::world::components::location::Location;
use crate::ripper::world::world::World;

use crate::ripper::world::spatial::index::build_solid_index;

use super::fixture::{
    overlap_test_world,
    spawn_overlap_entity,
};

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn assert_index_consistency(world: &World) {
    let reconstructed =
        build_solid_index(world).unwrap();

    assert_eq!(
        world.solid_index(),
        &reconstructed
    );

    assert_eq!(
        world.solid_index().entity_count(),
        world.entity_count()
    );
}

//-----------------------------------------------------
// Tests - Spatial Index Synchronization
//-----------------------------------------------------

#[test]
fn new_world_has_consistent_empty_index() {
    let (world, _, _) = overlap_test_world();

    assert_eq!(
        world.solid_index().entity_count(),
        0
    );

    assert_index_consistency(&world);
}

#[test]
fn spawning_automatically_updates_index() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 1),
        "test:solid",
    );

    assert!(world.solid_index().contains_entity(entity));

    assert_eq!(
        world.solid_index()
            .entities_at(level, Position::new(1, 2))
            .collect::<Vec<_>>(),
        vec![entity]
    );

    assert_index_consistency(&world);
}

#[test]
fn spawning_non_solid_entity_updates_reverse_index() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 1),
        "test:plate",
    );

    assert!(world.solid_index().contains_entity(entity));

    assert_eq!(
        world.solid_index().occupied_cell_count(),
        0
    );

    assert_index_consistency(&world);
}

#[test]
fn despawning_preserves_other_occupants() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(1, 1);

    let a = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let b = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    world.despawn_entity(a).unwrap();

    assert!(!world.solid_index().contains_entity(a));

    assert_eq!(
        world.solid_index()
            .entities_at(level, position)
            .collect::<Vec<_>>(),
        vec![b]
    );

    assert_index_consistency(&world);
}

#[test]
fn rejected_spawn_preserves_spatial_index() {
    let (mut world, level, _) = overlap_test_world();

    spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 1),
        "test:solid",
    );

    let before = build_solid_index(&world).unwrap();

    let def_id = world.registry()
        .id_of::<EntityDef>("test:solid")
        .unwrap();

    let invalid_location = Location::new(
        level,
        Position::new(usize::MAX, usize::MAX),
    );

    assert!(
        world.spawn_entity(
            def_id,
            invalid_location
        ).is_err()
    );

    assert_eq!(world.solid_index(), &before);

    assert_index_consistency(&world);
}

#[test]
fn repeated_despawn_preserves_spatial_index() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 1),
        "test:solid",
    );

    world.despawn_entity(entity).unwrap();

    assert!(world.despawn_entity(entity).is_none());

    assert_index_consistency(&world);
}

#[test]
fn level_removal_preserves_index_consistency() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let a = spawn_overlap_entity(
        &mut world,
        level_a,
        Position::new(1, 1),
        "test:solid",
    );

    let b = spawn_overlap_entity(
        &mut world,
        level_b,
        Position::new(1, 1),
        "test:solid",
    );

    assert!(world.remove_level(level_a).is_err());

    assert_index_consistency(&world);

    world.despawn_entity(a).unwrap();
    world.remove_level(level_a).unwrap();

    assert!(!world.solid_index().contains_entity(a));
    assert!(world.solid_index().contains_entity(b));

    assert_index_consistency(&world);
}