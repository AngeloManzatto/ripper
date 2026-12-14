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
// Spatial Query Consistency
//-----------------------------------------------------

#[test]
fn spatial_queries_reject_foreign_levels() {
    let (mut world_a, level_a) =
        world_with_spawn_test_level();

    let (mut world_b, level_b) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);
    let position = Position::new(1, 2);

    let anchor_a = Location::new(level_a, position);
    let anchor_b = Location::new(level_b, position);

    let a = world_a.spawn_entity(
        def_id,
        anchor_a,
    ).unwrap();

    let b = world_b.spawn_entity(
        def_id,
        anchor_b,
    ).unwrap();

    assert_eq!(a.value(), b.value());
    assert_ne!(a, b);

    assert_eq!(level_a.value(), level_b.value());
    assert_ne!(level_a, level_b);

    assert_eq!(world_a.entities_on_level(level_b).count(), 0);
    assert_eq!(world_b.entities_on_level(level_a).count(), 0);

    assert_eq!(world_a.entities_at_anchor(anchor_b).count(), 0);
    assert_eq!(world_b.entities_at_anchor(anchor_a).count(), 0);

    assert_eq!(
        world_a.entities_at_anchor(anchor_a).collect::<Vec<_>>(),
        vec![(a, &anchor_a)]
    );

    assert_eq!(
        world_b.entities_at_anchor(anchor_b).collect::<Vec<_>>(),
        vec![(b, &anchor_b)]
    );
}

#[test]
fn generic_and_spatial_queries_are_consistent() {
    let (mut world, level_a, level_b) =
        world_with_two_spawn_test_levels();

    let def_id = EntityDefId::new(0);

    let anchors = [
        Location::new(level_a, Position::new(0, 1)),
        Location::new(level_b, Position::new(0, 1)),
        Location::new(level_a, Position::new(1, 2)),
    ];

    for anchor in anchors {
        world.spawn_entity(def_id, anchor).unwrap();
    }

    let all: Vec<_> = world
        .query::<Location>()
        .collect();

    assert_eq!(all.len(), 3);
    assert_eq!(all.len(), world.entity_count());
    assert_eq!(all.len(), world.location_count());

    for (id, location) in all {
        assert_eq!(
            world.get_component::<Location>(id),
            Some(location)
        );

        assert!(
            world.entities_on_level(location.level_id())
                .any(|(other_id, _)| other_id == id)
        );

        assert!(
            world.entities_at_anchor(*location)
                .any(|(other_id, _)| other_id == id)
        );
    }

    assert_eq!(
        world.entities_on_level(level_a).count()
            + world.entities_on_level(level_b).count(),
        world.entity_count()
    );
}

#[test]
fn failed_spawn_preserves_existing_component_data() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let anchor = Location::new(
        level_id,
        Position::new(1, 2),
    );

    let id = world.spawn_entity(
        def_id,
        anchor,
    ).unwrap();

    let before: Vec<_> = world
        .query::<Location>()
        .map(|(id, location)| (id, *location))
        .collect();

    let invalid_anchor = Location::new(
        level_id,
        Position::new(100, 100),
    );

    assert!(
        world.spawn_entity(
            def_id,
            invalid_anchor,
        ).is_err()
    );

    let after: Vec<_> = world
        .query::<Location>()
        .map(|(id, location)| (id, *location))
        .collect();

    assert_eq!(before, after);

    assert_eq!(
        world.get_component::<Location>(id),
        Some(&anchor)
    );

    assert_eq!(
        world.entities_at_anchor(anchor).count(),
        1
    );
}
