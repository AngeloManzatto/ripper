//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;
use crate::ripper::world::components::location::Location;

use super::fixture::{
    world_with_spawn_test_level,
    world_with_two_spawn_test_levels,
};

//-----------------------------------------------------
// Anchor Spatial Queries
//-----------------------------------------------------

#[test]
fn world_queries_entities_at_requested_anchor() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let anchor_a = Location::new(
        level_id,
        Position::new(0, 1),
    );

    let anchor_b = Location::new(
        level_id,
        Position::new(1, 2),
    );

    let a = world.spawn_entity(
        def_id,
        anchor_a,
    ).unwrap();

    world.spawn_entity(
        def_id,
        anchor_b,
    ).unwrap();

    let actual: Vec<_> = world
        .entities_at_anchor(anchor_a)
        .collect();

    assert_eq!(
        actual,
        vec![(a, &anchor_a)]
    );
}

#[test]
fn world_query_returns_multiple_entities_at_same_anchor() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let anchor = Location::new(
        level_id,
        Position::new(1, 2),
    );

    let a = world.spawn_entity(
        def_id,
        anchor,
    ).unwrap();

    let b = world.spawn_entity(
        def_id,
        anchor,
    ).unwrap();

    let actual: Vec<_> = world
        .entities_at_anchor(anchor)
        .collect();

    assert_eq!(
        actual,
        vec![
            (a, &anchor),
            (b, &anchor),
        ]
    );
}

#[test]
fn world_anchor_query_distinguishes_levels() {
    let (mut world, level_a, level_b) =
        world_with_two_spawn_test_levels();

    let def_id = EntityDefId::new(0);
    let position = Position::new(1, 2);

    let anchor_a = Location::new(level_a, position);
    let anchor_b = Location::new(level_b, position);

    let a = world.spawn_entity(
        def_id,
        anchor_a,
    ).unwrap();

    let b = world.spawn_entity(
        def_id,
        anchor_b,
    ).unwrap();

    let entities_a: Vec<_> = world
        .entities_at_anchor(anchor_a)
        .collect();

    let entities_b: Vec<_> = world
        .entities_at_anchor(anchor_b)
        .collect();

    assert_eq!(entities_a, vec![(a, &anchor_a)]);
    assert_eq!(entities_b, vec![(b, &anchor_b)]);
}

#[test]
fn world_anchor_query_returns_empty_for_invalid_or_empty_anchor() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    world.spawn_entity(
        EntityDefId::new(0),
        Location::new(
            level_id,
            Position::new(0, 1),
        ),
    ).unwrap();

    let empty_anchor = Location::new(
        level_id,
        Position::new(1, 2),
    );

    let invalid_anchor = Location::new(
        level_id,
        Position::new(100, 100),
    );

    assert_eq!(
        world.entities_at_anchor(empty_anchor).count(),
        0
    );

    assert_eq!(
        world.entities_at_anchor(invalid_anchor).count(),
        0
    );
}
