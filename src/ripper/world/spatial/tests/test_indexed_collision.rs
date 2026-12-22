//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::position::Position;

use crate::ripper::world::ids::{
    EntityId,
    LevelId,
};

use crate::ripper::world::world::World;

use crate::ripper::world::spatial::collision::{
    entity_overlaps,
    indexed_entity_overlaps,
    EntityOverlap,
};

use crate::ripper::world::spatial::index::{
    build_solid_index,
    SpatialIndex,
};

use super::fixture::{
    overlap_test_world,
    spawn_overlap_entity,
};

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn assert_matches_reference(
    world: &World,
    index: &SpatialIndex,
    level_id: LevelId,
    candidate: &[Position],
    exclude: Option<EntityId>,
) {
    let reference = entity_overlaps(
        world,
        level_id,
        candidate,
        exclude,
    ).unwrap();

    let indexed = indexed_entity_overlaps(
        index,
        level_id,
        candidate,
        exclude,
    );

    assert_eq!(indexed, reference);
}

//-----------------------------------------------------
// Tests - Indexed Collision
//-----------------------------------------------------

#[test]
fn empty_index_has_no_overlaps() {
    let (world, level, _) = overlap_test_world();

    let index = build_solid_index(&world).unwrap();

    assert!(
        indexed_entity_overlaps(
            &index,
            level,
            &[Position::new(1, 1)],
            None,
        ).is_empty()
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

    let index = build_solid_index(&world).unwrap();

    assert!(
        indexed_entity_overlaps(
            &index, level, &[], None
        ).is_empty()
    );
}

#[test]
fn detects_overlaps_in_deterministic_order() {
    let (mut world, level, _) = overlap_test_world();

    let a = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 1),
        "test:solid",
    );

    let b = spawn_overlap_entity(
        &mut world,
        level,
        Position::new(1, 2),
        "test:solid",
    );

    let index = build_solid_index(&world).unwrap();

    let first = Position::new(1, 3);
    let second = Position::new(1, 2);

    let candidate = [first, second];

    assert_eq!(
        indexed_entity_overlaps(
            &index,
            level,
            &candidate,
            None,
        ),
        vec![
            EntityOverlap {
                entity_id: a,
                position: second,
            },
            EntityOverlap {
                entity_id: b,
                position: first,
            },
        ]
    );

    assert_matches_reference(
        &world, &index, level, &candidate, None
    );
}

#[test]
fn indexed_query_excludes_specified_entity() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(1, 1);

    let actor = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let obstacle = spawn_overlap_entity(
        &mut world, level, position, "test:solid"
    );

    let index = build_solid_index(&world).unwrap();

    assert_eq!(
        indexed_entity_overlaps(
            &index,
            level,
            &[position],
            Some(actor),
        ),
        vec![EntityOverlap {
            entity_id: obstacle,
            position,
        }]
    );
}

#[test]
fn indexed_query_respects_level_isolation() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let position = Position::new(1, 1);

    let a = spawn_overlap_entity(
        &mut world, level_a, position, "test:solid"
    );

    spawn_overlap_entity(
        &mut world, level_b, position, "test:solid"
    );

    let index = build_solid_index(&world).unwrap();

    assert_eq!(
        indexed_entity_overlaps(
            &index,
            level_a,
            &[position],
            None,
        ),
        vec![EntityOverlap {
            entity_id: a,
            position,
        }]
    );
}

#[test]
fn indexed_query_ignores_non_solid_entity() {
    let (mut world, level, _) = overlap_test_world();

    let position = Position::new(1, 1);

    spawn_overlap_entity(
        &mut world, level, position, "test:plate"
    );

    let index = build_solid_index(&world).unwrap();

    assert!(
        indexed_entity_overlaps(
            &index, level, &[position], None
        ).is_empty()
    );
}

#[test]
fn repeated_candidate_cells_do_not_duplicate_results() {
    let (mut world, level, _) = overlap_test_world();

    let a = Position::new(1, 1);
    let b = Position::new(1, 2);

    let entity = spawn_overlap_entity(
        &mut world, level, a, "test:solid"
    );

    let index = build_solid_index(&world).unwrap();

    assert_eq!(
        indexed_entity_overlaps(
            &index,
            level,
            &[b, a, b, a],
            None,
        ),
        vec![EntityOverlap {
            entity_id: entity,
            position: b,
        }]
    );
}

//-----------------------------------------------------
// Tests - Differential Comparison
//-----------------------------------------------------

#[test]
fn indexed_queries_match_reference_across_levels() {
    let (mut world, level_a, level_b) =
        overlap_test_world();

    let actor = spawn_overlap_entity(
        &mut world,
        level_a,
        Position::new(0, 0),
        "test:solid",
    );

    spawn_overlap_entity(
        &mut world,
        level_a,
        Position::new(0, 1),
        "test:solid",
    );

    spawn_overlap_entity(
        &mut world,
        level_a,
        Position::new(1, 2),
        "test:solid",
    );

    spawn_overlap_entity(
        &mut world,
        level_a,
        Position::new(2, 1),
        "test:plate",
    );

    spawn_overlap_entity(
        &mut world,
        level_b,
        Position::new(1, 1),
        "test:solid",
    );

    let index = build_solid_index(&world).unwrap();

    for level in [level_a, level_b] {
        for row in 0..3 {
            for col in 0..4 {
                let position = Position::new(row, col);

                let candidate = [
                    position,
                    Position::new(0, 1),
                ];

                assert_matches_reference(
                    &world,
                    &index,
                    level,
                    &[position],
                    None,
                );

                assert_matches_reference(
                    &world,
                    &index,
                    level,
                    &candidate,
                    None,
                );

                assert_matches_reference(
                    &world,
                    &index,
                    level,
                    &candidate,
                    Some(actor),
                );
            }
        }
    }
}