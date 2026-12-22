//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::test_support::{empty, wall};

use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;
use crate::ripper::content::{Registry, RegistryDefs};

use crate::ripper::world::level::Level;
use crate::ripper::world::spatial::collision::{
    EntityOverlap, EntityOverlapError, TerrainCollisionError, entity_overlaps, first_solid_overlap,
    validate_terrain_collision,
};

use crate::ripper::world::spatial::footprint::solid_cells;

use super::fixture::{
    create_level,
    overlap_test_world,
    spawn_overlap_entity,
};

//-----------------------------------------------------
// Tests - Terrain collision
//-----------------------------------------------------

#[test]
fn accepts_walkable_terrain() {
    let level = create_level(
        "...\n\
         ...",
    );

    let cells = vec![
        Position::new(0, 0),
        Position::new(0, 1),
        Position::new(1, 1),
    ];

    assert_eq!(validate_terrain_collision(&cells, &level), Ok(()));
}

#[test]
fn rejects_blocked_terrain() {
    let level = create_level(
        ".#.\n\
         ...",
    );

    let blocked = Position::new(0, 1);
    let def_id = *level.terrain().get(blocked).unwrap();

    let cells = vec![Position::new(0, 0), blocked];

    assert_eq!(
        validate_terrain_collision(&cells, &level),
        Err(TerrainCollisionError::BlockedTerrain {
            position: blocked,
            def_id,
        })
    );
}

#[test]
fn rejects_out_of_bounds_position() {
    let level = create_level(
        "...\n\
         ...",
    );

    let position = Position::new(2, 0);

    assert_eq!(
        validate_terrain_collision(&[position], &level),
        Err(TerrainCollisionError::PositionOutOfBounds { position })
    );
}

#[test]
fn accepts_empty_footprint() {
    let level = create_level("###");

    assert_eq!(validate_terrain_collision(&[], &level), Ok(()));
}

#[test]
fn ignores_non_solid_cells_over_blocked_terrain() {
    let level = create_level(
        ".#\n\
         ..",
    );

    let mut collision = Grid::new(2, 2, true);

    *collision.get_mut(Position::new(0, 1)).unwrap() = false;

    let cells = solid_cells(Position::new(0, 0), &collision).unwrap();

    assert_eq!(validate_terrain_collision(&cells, &level), Ok(()));
}

#[test]
fn reports_first_blocked_position() {
    let level = create_level(".##");

    let first = Position::new(0, 1);

    let def_id = *level.terrain().get(first).unwrap();

    let cells = vec![Position::new(0, 0), first, Position::new(0, 2)];

    assert_eq!(
        validate_terrain_collision(&cells, &level),
        Err(TerrainCollisionError::BlockedTerrain {
            position: first,
            def_id,
        })
    );
}

#[test]
fn collision_depends_on_walkability_not_transparency() {
    let mut floor = empty();
    floor.transparent = false;

    let mut barrier = wall();
    barrier.transparent = true;

    let registry = Arc::new(Registry::new(RegistryDefs {
        terrains: vec![floor, barrier],
        ..Default::default()
    }));

    let level = Level::from_layout(".#", registry).unwrap();

    assert_eq!(
        validate_terrain_collision(&[Position::new(0, 0)], &level,),
        Ok(())
    );

    let position = Position::new(0, 1);
    let def_id = *level.terrain().get(position).unwrap();

    assert_eq!(
        validate_terrain_collision(&[position], &level),
        Err(TerrainCollisionError::BlockedTerrain { position, def_id })
    );
}

//-----------------------------------------------------
// Tests - Solid Overlap
//-----------------------------------------------------

#[test]
fn adjacent_footprints_do_not_overlap() {
    let candidate = [Position::new(2, 2), Position::new(2, 3)];

    let obstacle = [Position::new(2, 4), Position::new(2, 5)];

    assert_eq!(first_solid_overlap(&candidate, &obstacle), None);
}

#[test]
fn identical_single_cells_overlap() {
    let position = Position::new(4, 7);

    assert_eq!(
        first_solid_overlap(&[position], &[position]),
        Some(position)
    );
}

#[test]
fn partially_overlapping_footprints_are_detected() {
    let candidate = [
        Position::new(1, 1),
        Position::new(1, 2),
        Position::new(2, 1),
    ];

    let obstacle = [Position::new(2, 1), Position::new(2, 2)];

    assert_eq!(
        first_solid_overlap(&candidate, &obstacle),
        Some(Position::new(2, 1))
    );
}

#[test]
fn empty_footprints_do_not_overlap() {
    let cells = [Position::new(1, 1)];

    assert_eq!(first_solid_overlap(&[], &cells), None);

    assert_eq!(first_solid_overlap(&cells, &[]), None);

    assert_eq!(first_solid_overlap(&[], &[]), None);
}

#[test]
fn interlocking_collision_masks_do_not_overlap() {
    let anchor = Position::new(3, 3);

    let mut mask_a = Grid::new(2, 2, false);
    let mut mask_b = Grid::new(2, 2, false);

    *mask_a.get_mut(Position::new(0, 0)).unwrap() = true;
    *mask_a.get_mut(Position::new(1, 0)).unwrap() = true;

    *mask_b.get_mut(Position::new(0, 1)).unwrap() = true;
    *mask_b.get_mut(Position::new(1, 1)).unwrap() = true;

    let cells_a = solid_cells(anchor, &mask_a).unwrap();
    let cells_b = solid_cells(anchor, &mask_b).unwrap();

    assert_eq!(first_solid_overlap(&cells_a, &cells_b), None);
}

#[test]
fn different_anchors_can_produce_overlap() {
    let mask_a = Grid::new(2, 1, true);
    let mask_b = Grid::new(1, 1, true);

    let cells_a = solid_cells(Position::new(3, 3), &mask_a).unwrap();

    let cells_b = solid_cells(Position::new(3, 4), &mask_b).unwrap();

    assert_eq!(
        first_solid_overlap(&cells_a, &cells_b),
        Some(Position::new(3, 4))
    );
}

#[test]
fn overlap_preserves_candidate_iteration_order() {
    let first = Position::new(5, 5);
    let second = Position::new(1, 1);

    let candidate = [first, second];
    let obstacle = [second, first];

    assert_eq!(first_solid_overlap(&candidate, &obstacle), Some(first));

    assert_eq!(
        first_solid_overlap(&candidate, &[first, second]),
        Some(first)
    );
}

//-----------------------------------------------------
// Tests - Runtime entity overlaps
//-----------------------------------------------------

#[test]
fn detects_overlap_beyond_entity_anchor() {
    let (mut world, level, _) = overlap_test_world();

    let entity = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 1),
        "test:solid",
    );

    let position = Position::new(1, 2);

    assert_eq!(
        entity_overlaps(
            &world, level, &[position], None
        ).unwrap(),
        vec![EntityOverlap {
            entity_id: entity,
            position,
        }]
    );
}

#[test]
fn ignores_entities_on_other_levels() {
    let (mut world, a, b) = overlap_test_world();

    let position = Position::new(1, 1);

    spawn_overlap_entity(
        &mut world, b, position, "test:solid"
    );

    assert!(
        entity_overlaps(
            &world, a, &[position], None
        ).unwrap().is_empty()
    );
}

#[test]
fn excludes_the_specified_entity() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(1, 1);

    let actor = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let obstacle = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    assert_eq!(
        entity_overlaps(
            &world, level, &[position], Some(actor)
        ).unwrap(),
        vec![EntityOverlap {
            entity_id: obstacle,
            position,
        }]
    );
}

#[test]
fn empty_candidate_has_no_overlaps() {
    let (mut world, level, _) = overlap_test_world();

    spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 1),
        "test:solid",
    );

    assert!(
        entity_overlaps(
            &world, level, &[], None
        ).unwrap().is_empty()
    );
}

#[test]
fn non_solid_entity_does_not_produce_solid_overlap() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(1, 1);

    spawn_overlap_entity(
        &mut world, level, position, "test:plate"
    );

    assert!(
        entity_overlaps(
            &world, level, &[position], None
        ).unwrap().is_empty()
    );
}

#[test]
fn reports_all_overlapping_entities() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(1, 1);

    let a = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let b = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    assert_eq!(
        entity_overlaps(
            &world, level, &[position], None
        ).unwrap(),
        vec![
            EntityOverlap {
                entity_id: a,
                position,
            },
            EntityOverlap {
                entity_id: b,
                position,
            },
        ]
    );
}

#[test]
fn despawned_entity_does_not_produce_overlap() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(1, 1);

    let entity = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    world.despawn_entity(entity).unwrap();

    assert!(
        entity_overlaps(
            &world, level, &[position], None
        ).unwrap().is_empty()
    );
}

#[test]
fn rejects_foreign_level() {
    let (world, _, _) = overlap_test_world();
    let (_other_world, foreign_level, _) =
        overlap_test_world();

    assert_eq!(
        entity_overlaps(
            &world,
            foreign_level,
            &[Position::new(1, 1)],
            None,
        ),
        Err(EntityOverlapError::UnknownLevel(
            foreign_level
        ))
    );
}