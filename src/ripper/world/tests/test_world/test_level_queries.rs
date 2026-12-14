//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;
use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::LevelId;

use super::fixture::{
    world_with_spawn_test_level,
    world_with_two_spawn_test_levels,
};

//-----------------------------------------------------
// Level Spatial Queries
//-----------------------------------------------------

#[test]
fn world_queries_entities_on_requested_level() {
    let (mut world, level_a, level_b) =
        world_with_two_spawn_test_levels();

    let def_id = EntityDefId::new(0);

    let location_a = Location::new(
        level_a,
        Position::new(0, 1),
    );

    let location_b = Location::new(
        level_b,
        Position::new(0, 1),
    );

    let location_c = Location::new(
        level_a,
        Position::new(1, 2),
    );

    let a = world.spawn_entity(
        def_id,
        location_a,
    ).unwrap();

    let b = world.spawn_entity(
        def_id,
        location_b,
    ).unwrap();

    let c = world.spawn_entity(
        def_id,
        location_c,
    ).unwrap();

    let entities_a: Vec<_> = world
        .entities_on_level(level_a)
        .collect();

    let entities_b: Vec<_> = world
        .entities_on_level(level_b)
        .collect();

    assert_eq!(
        entities_a,
        vec![
            (a, &location_a),
            (c, &location_c),
        ]
    );

    assert_eq!(
        entities_b,
        vec![(b, &location_b)]
    );
}

#[test]
fn world_level_query_returns_empty_for_unoccupied_level() {
    let (mut world, level_a, level_b) =
        world_with_two_spawn_test_levels();

    world.spawn_entity(
        EntityDefId::new(0),
        Location::new(
            level_a,
            Position::new(0, 1),
        ),
    ).unwrap();

    assert_eq!(world.entities_on_level(level_a).count(), 1);
    assert_eq!(world.entities_on_level(level_b).count(), 0);
}

#[test]
fn world_level_query_returns_empty_for_unknown_level() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    world.spawn_entity(
        EntityDefId::new(0),
        Location::new(
            level_id,
            Position::new(0, 1),
        ),
    ).unwrap();

    let unknown_level_id = LevelId::new(
        level_id.namespace(),
        level_id.value() + 1,
    );

    assert_eq!(
        world.entities_on_level(unknown_level_id).count(),
        0
    );
}
