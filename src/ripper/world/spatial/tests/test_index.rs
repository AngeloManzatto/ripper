//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::position::Position;
use crate::ripper::world::spatial::index::{
    build_solid_index,
    SpatialIndex,
    SpatialIndexError,
};

use super::fixture::{
    overlap_test_world,
    spawn_overlap_entity,
};

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::world::components::location::Location;
use crate::ripper::world::world::{
    SpawnError,
    PlacementError,
};

//-----------------------------------------------------
// Tests - Spatial Index
//-----------------------------------------------------

#[test]
fn new_index_is_empty() {
    let index = SpatialIndex::new();

    assert_eq!(index.entity_count(), 0);
    assert_eq!(index.occupied_cell_count(), 0);
}

#[test]
fn indexes_multiple_cells_of_one_entity() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 1),
        "test:solid",
    );

    let cells = [
        Position::new(1, 1),
        Position::new(1, 2),
    ];

    let mut index = SpatialIndex::new();

    index.insert(entity, level, &cells).unwrap();

    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 2);

    for position in cells {
        assert_eq!(
            index.entities_at(level, position)
                .collect::<Vec<_>>(),
            vec![entity]
        );
    }

    assert_eq!(
        index.footprint_of(entity),
        Some((level, cells.as_slice()))
    );
}

#[test]
fn supports_multiple_entities_in_same_cell() {
    let (mut world, level, _) = overlap_test_world();
    let position = Position::new(1, 1);

    let a = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let b = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let mut index = SpatialIndex::new();

    // Deliberately insert in reverse identity order.
    index.insert(b, level, &[position]).unwrap();
    index.insert(a, level, &[position]).unwrap();

    assert_eq!(
        index.entities_at(level, position)
            .collect::<Vec<_>>(),
        vec![a, b]
    );

    assert_eq!(index.entity_count(), 2);
    assert_eq!(index.occupied_cell_count(), 1);
}

#[test]
fn separates_identical_positions_on_different_levels() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let position = Position::new(1, 1);

    let a = spawn_overlap_entity(
        &mut world, level_a, position, "test:solid"
    );

    let b = spawn_overlap_entity(
        &mut world, level_b, position, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(a, level_a, &[position]).unwrap();
    index.insert(b, level_b, &[position]).unwrap();

    assert_eq!(
        index.entities_at(level_a, position)
            .collect::<Vec<_>>(),
        vec![a]
    );

    assert_eq!(
        index.entities_at(level_b, position)
            .collect::<Vec<_>>(),
        vec![b]
    );

    assert_eq!(index.occupied_cell_count(), 2);
}

#[test]
fn unoccupied_cell_returns_no_entities() {
    let (_world, level, _) = overlap_test_world();

    let index = SpatialIndex::new();

    assert_eq!(
        index.entities_at(
            level,
            Position::new(0, 0),
        ).count(),
        0
    );
}

#[test]
fn accepts_empty_footprint() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 1),
        "test:plate",
    );

    let mut index = SpatialIndex::new();

    index.insert(entity, level, &[]).unwrap();

    assert!(index.contains_entity(entity));
    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 0);

    assert!(
        index.footprint_of(entity)
            .unwrap().1.is_empty()
    );
}

#[test]
fn duplicate_positions_are_stored_only_once() {
    let (mut world, level, _) = overlap_test_world();
    let position = Position::new(1, 1);

    let entity = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(
        entity,
        level,
        &[position, position, position],
    ).unwrap();

    assert_eq!(index.occupied_cell_count(), 1);

    assert_eq!(
        index.entities_at(level, position)
            .collect::<Vec<_>>(),
        vec![entity]
    );

    assert_eq!(
        index.footprint_of(entity).unwrap().1,
        &[position]
    );
}

#[test]
fn duplicate_entity_insertion_preserves_index() {
    let (mut world, level, _) = overlap_test_world();

    let original = Position::new(1, 1);
    let proposed = Position::new(1, 2);

    let entity = spawn_overlap_entity(
        &mut world, level, original, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(entity, level, &[original]).unwrap();

    assert_eq!(
        index.insert(entity, level, &[proposed]),
        Err(SpatialIndexError::AlreadyIndexed(entity))
    );

    assert_eq!(
        index.entities_at(level, original)
            .collect::<Vec<_>>(),
        vec![entity]
    );

    assert_eq!(
        index.entities_at(level, proposed).count(),
        0
    );

    assert_eq!(
        index.footprint_of(entity).unwrap().1,
        &[original]
    );

    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 1);
}

//-----------------------------------------------------
// Tests - Spatial Index Removal
//-----------------------------------------------------

#[test]
fn removal_cleans_every_footprint_cell() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 1),
        "test:solid",
    );

    let cells = [
        Position::new(1, 1),
        Position::new(1, 2),
    ];

    let mut index = SpatialIndex::new();

    index.insert(entity, level, &cells).unwrap();
    index.remove(entity).unwrap();

    assert!(!index.contains_entity(entity));
    assert_eq!(index.footprint_of(entity), None);
    assert_eq!(index.entity_count(), 0);
    assert_eq!(index.occupied_cell_count(), 0);

    for position in cells {
        assert_eq!(
            index.entities_at(level, position).count(),
            0
        );
    }
}

#[test]
fn removal_preserves_other_occupants() {
    let (mut world, level, _) = overlap_test_world();

    let exclusive = Position::new(1, 1);
    let shared = Position::new(1, 2);
    let other = Position::new(1, 3);

    let a = spawn_overlap_entity(
        &mut world, level, exclusive, "test:solid"
    );

    let b = spawn_overlap_entity(
        &mut world, level, shared, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(a, level, &[exclusive, shared]).unwrap();
    index.insert(b, level, &[shared, other]).unwrap();

    index.remove(a).unwrap();

    assert_eq!(
        index.entities_at(level, exclusive).count(),
        0
    );

    assert_eq!(
        index.entities_at(level, shared)
            .collect::<Vec<_>>(),
        vec![b]
    );

    assert_eq!(
        index.entities_at(level, other)
            .collect::<Vec<_>>(),
        vec![b]
    );

    assert_eq!(
        index.footprint_of(b).unwrap().1,
        &[shared, other]
    );

    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 2);
}

#[test]
fn removes_empty_footprint() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 1),
        "test:plate",
    );

    let mut index = SpatialIndex::new();

    index.insert(entity, level, &[]).unwrap();
    index.remove(entity).unwrap();

    assert!(!index.contains_entity(entity));
    assert_eq!(index.entity_count(), 0);
    assert_eq!(index.occupied_cell_count(), 0);
}

#[test]
fn rejects_removal_of_unknown_entity() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(1, 1);

    let existing = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let unknown = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(existing, level, &[position]).unwrap();

    assert_eq!(
        index.remove(unknown),
        Err(SpatialIndexError::NotIndexed(unknown))
    );

    assert_eq!(
        index.entities_at(level, position)
            .collect::<Vec<_>>(),
        vec![existing]
    );

    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 1);
}

#[test]
fn rejects_repeated_removal() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(1, 1);

    let entity = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(entity, level, &[position]).unwrap();
    index.remove(entity).unwrap();

    assert_eq!(
        index.remove(entity),
        Err(SpatialIndexError::NotIndexed(entity))
    );

    assert_eq!(index.entity_count(), 0);
    assert_eq!(index.occupied_cell_count(), 0);
}

#[test]
fn removal_preserves_other_levels() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let position = Position::new(1, 1);

    let a = spawn_overlap_entity(
        &mut world, level_a, position, "test:solid"
    );

    let b = spawn_overlap_entity(
        &mut world, level_b, position, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(a, level_a, &[position]).unwrap();
    index.insert(b, level_b, &[position]).unwrap();

    index.remove(a).unwrap();

    assert_eq!(
        index.entities_at(level_a, position).count(),
        0
    );

    assert_eq!(
        index.entities_at(level_b, position)
            .collect::<Vec<_>>(),
        vec![b]
    );

    assert!(index.contains_entity(b));
    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 1);
}

#[test]
fn removed_footprint_can_be_indexed_again() {
    let (mut world, level, _) = overlap_test_world();

    let original = Position::new(1, 1);
    let destination = Position::new(2, 2);

    let entity = spawn_overlap_entity(
        &mut world, level, original, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(entity, level, &[original]).unwrap();
    index.remove(entity).unwrap();

    index.insert(entity, level, &[destination]).unwrap();

    assert_eq!(
        index.entities_at(level, original).count(),
        0
    );

    assert_eq!(
        index.entities_at(level, destination)
            .collect::<Vec<_>>(),
        vec![entity]
    );

    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 1);
}

//-----------------------------------------------------
// Tests - Spatial Index Replacement
//-----------------------------------------------------

#[test]
fn replacement_updates_changed_cells() {
    let (mut world, level, _) = overlap_test_world();

    let a = Position::new(1, 1);
    let b = Position::new(1, 2);
    let c = Position::new(1, 3);

    let entity = spawn_overlap_entity(
        &mut world, level, a, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(entity, level, &[a, b]).unwrap();
    index.replace(entity, level, &[b, c]).unwrap();

    assert_eq!(
        index.entities_at(level, a).count(),
        0
    );

    assert_eq!(
        index.entities_at(level, b)
            .collect::<Vec<_>>(),
        vec![entity]
    );

    assert_eq!(
        index.entities_at(level, c)
            .collect::<Vec<_>>(),
        vec![entity]
    );

    assert_eq!(
        index.footprint_of(entity).unwrap().1,
        &[b, c]
    );

    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 2);
}

#[test]
fn replacement_preserves_other_occupants() {
    let (mut world, level, _) = overlap_test_world();

    let shared = Position::new(1, 1);
    let destination = Position::new(1, 2);

    let a = spawn_overlap_entity(
        &mut world, level, shared, "test:solid"
    );

    let b = spawn_overlap_entity(
        &mut world, level, shared, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(a, level, &[shared]).unwrap();
    index.insert(b, level, &[shared]).unwrap();

    index.replace(a, level, &[destination]).unwrap();

    assert_eq!(
        index.entities_at(level, shared)
            .collect::<Vec<_>>(),
        vec![b]
    );

    assert_eq!(
        index.entities_at(level, destination)
            .collect::<Vec<_>>(),
        vec![a]
    );

    assert_eq!(
        index.footprint_of(b).unwrap().1,
        &[shared]
    );
}

#[test]
fn replacement_supports_level_changes() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let position = Position::new(1, 1);

    let entity = spawn_overlap_entity(
        &mut world, level_a, position, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(
        entity, level_a, &[position]
    ).unwrap();

    index.replace(
        entity, level_b, &[position]
    ).unwrap();

    assert_eq!(
        index.entities_at(level_a, position).count(),
        0
    );

    assert_eq!(
        index.entities_at(level_b, position)
            .collect::<Vec<_>>(),
        vec![entity]
    );

    assert_eq!(
        index.footprint_of(entity).unwrap().0,
        level_b
    );

    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 1);
}

#[test]
fn replacement_supports_empty_footprints() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(1, 1);

    let entity = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(entity, level, &[position]).unwrap();
    index.replace(entity, level, &[]).unwrap();

    assert!(index.contains_entity(entity));
    assert_eq!(index.occupied_cell_count(), 0);

    assert!(
        index.footprint_of(entity).unwrap().1.is_empty()
    );

    index.replace(entity, level, &[position]).unwrap();

    assert_eq!(
        index.entities_at(level, position)
            .collect::<Vec<_>>(),
        vec![entity]
    );

    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 1);
}

#[test]
fn replacement_normalizes_duplicate_positions() {
    let (mut world, level, _) = overlap_test_world();

    let a = Position::new(1, 1);
    let b = Position::new(1, 2);

    let entity = spawn_overlap_entity(
        &mut world, level, a, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(entity, level, &[a, b]).unwrap();

    index.replace(
        entity,
        level,
        &[b, a, b, a],
    ).unwrap();

    assert_eq!(
        index.footprint_of(entity).unwrap().1,
        &[b, a]
    );

    assert_eq!(index.occupied_cell_count(), 2);

    for position in [a, b] {
        assert_eq!(
            index.entities_at(level, position)
                .collect::<Vec<_>>(),
            vec![entity]
        );
    }
}

#[test]
fn identical_replacement_preserves_index() {
    let (mut world, level, _) = overlap_test_world();

    let cells = [
        Position::new(1, 1),
        Position::new(1, 2),
    ];

    let entity = spawn_overlap_entity(
        &mut world, level, cells[0], "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(entity, level, &cells).unwrap();
    index.replace(entity, level, &cells).unwrap();

    assert_eq!(
        index.footprint_of(entity),
        Some((level, cells.as_slice()))
    );

    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 2);

    for position in cells {
        assert_eq!(
            index.entities_at(level, position)
                .collect::<Vec<_>>(),
            vec![entity]
        );
    }
}

#[test]
fn rejects_replacement_of_unknown_entity() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(1, 1);

    let existing = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let unknown = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let mut index = SpatialIndex::new();

    index.insert(existing, level, &[position]).unwrap();

    assert_eq!(
        index.replace(unknown, level, &[position]),
        Err(SpatialIndexError::NotIndexed(unknown))
    );

    assert_eq!(
        index.entities_at(level, position)
            .collect::<Vec<_>>(),
        vec![existing]
    );

    assert_eq!(
        index.footprint_of(existing).unwrap().1,
        &[position]
    );

    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 1);
}

//-----------------------------------------------------
// Tests - Spatial Index World Integration
//-----------------------------------------------------

#[test]
fn builds_index_from_empty_world() {
    let (world, _, _) = overlap_test_world();

    let index = build_solid_index(&world).unwrap();

    assert_eq!(index.entity_count(), 0);
    assert_eq!(index.occupied_cell_count(), 0);
}

#[test]
fn builds_index_from_entity_definition() {
    let (mut world, level, _) = overlap_test_world();

    let anchor = Position::new(1, 1);

    let entity = spawn_overlap_entity(
        &mut world, level, anchor, "test:solid"
    );

    let index = build_solid_index(&world).unwrap();

    // The test:solid definition has a 2 x 1 mask.
    let expected = [
        Position::new(1, 1),
        Position::new(1, 2),
    ];

    assert_eq!(
        index.footprint_of(entity),
        Some((level, expected.as_slice()))
    );

    for position in expected {
        assert_eq!(
            index.entities_at(level, position)
                .collect::<Vec<_>>(),
            vec![entity]
        );
    }

    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 2);
}

#[test]
fn builds_index_across_multiple_levels() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let position = Position::new(1, 1);

    let a = spawn_overlap_entity(
        &mut world, level_a, position, "test:solid"
    );

    let b = spawn_overlap_entity(
        &mut world, level_b, position, "test:solid"
    );

    let index = build_solid_index(&world).unwrap();

    assert_eq!(
        index.entities_at(level_a, position)
            .collect::<Vec<_>>(),
        vec![a]
    );

    assert_eq!(
        index.entities_at(level_b, position)
            .collect::<Vec<_>>(),
        vec![b]
    );

    assert_eq!(index.entity_count(), 2);
    assert_eq!(index.occupied_cell_count(), 4);
}

#[test]
fn building_index_preserves_overlapping_entities() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(1, 1);

    let a = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let b = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let index = build_solid_index(&world).unwrap();

    assert_eq!(
        index.entities_at(level, position)
            .collect::<Vec<_>>(),
        vec![a, b]
    );

    assert_eq!(index.entity_count(), 2);
    assert_eq!(index.occupied_cell_count(), 2);
}

#[test]
fn building_index_registers_non_solid_entities() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(1, 1);

    let entity = spawn_overlap_entity(
        &mut world, level, position, "test:plate"
    );

    let index = build_solid_index(&world).unwrap();

    assert!(index.contains_entity(entity));

    assert!(
        index.footprint_of(entity).unwrap().1.is_empty()
    );

    assert_eq!(
        index.entities_at(level, position).count(),
        0
    );

    assert_eq!(index.entity_count(), 1);
    assert_eq!(index.occupied_cell_count(), 0);
}

#[test]
fn rebuilding_index_reflects_world_changes() {
    let (mut world, level, _) = overlap_test_world();

    let original = Position::new(1, 1);
    let destination = Position::new(2, 1);

    let a = spawn_overlap_entity(
        &mut world, level, original, "test:solid"
    );

    let before = build_solid_index(&world).unwrap();

    world.despawn_entity(a).unwrap();

    let b = spawn_overlap_entity(
        &mut world, level, destination, "test:solid"
    );

    let after = build_solid_index(&world).unwrap();

    assert!(before.contains_entity(a));
    assert!(!before.contains_entity(b));

    assert!(!after.contains_entity(a));
    assert!(after.contains_entity(b));

    assert_eq!(
        after.entities_at(level, original).count(),
        0
    );

    assert_eq!(
        after.entities_at(level, destination)
            .collect::<Vec<_>>(),
        vec![b]
    );
}

#[test]
fn building_index_after_rejected_spawn() {
    let (mut world, level, _) = overlap_test_world();

    spawn_overlap_entity(
        &mut world,
        level,
        Position::new(0, 0),
        "test:solid",
    );

    let before = build_solid_index(&world).unwrap();

    let def_id = world.registry()
        .id_of::<EntityDef>("test:solid")
        .unwrap();

    let location = Location::new(
        level,
        Position::new(0, 3),
    );

    let result = world.spawn_entity(
        def_id,
        location,
    );

    assert!(matches!(
        result,
        Err(
            SpawnError::InvalidPlacement(
                PlacementError::FootprintOutOfBounds {
                    level_id,
                    position,
                }
            )
        ) if level_id == level
            && position == Position::new(0, 4)
    ));

    assert_eq!(world.entity_count(), 1);
    assert_eq!(world.location_count(), 1);

    assert_eq!(world.solid_index(), &before);

    assert_eq!(
        build_solid_index(&world).unwrap(),
        before
    );
}