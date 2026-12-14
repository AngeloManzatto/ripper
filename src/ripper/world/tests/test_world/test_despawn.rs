//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;
use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::EntityId;

use super::fixture::{
    world_with_spawn_test_level,
    world_with_two_spawn_test_levels,
};

//-----------------------------------------------------
// Entity Despawning
//-----------------------------------------------------

#[test]
fn world_can_despawn_an_entity() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let location = Location::new(
        level_id,
        Position::new(1, 2),
    );

    let id = world.spawn_entity(
        def_id,
        location,
    ).unwrap();

    assert_eq!(world.entity_count(), 1);
    assert_eq!(world.location_count(), 1);

    let removed = world
        .despawn_entity(id)
        .unwrap();

    assert_eq!(removed.def_id(), def_id);

    assert_eq!(world.entity_count(), 0);
    assert_eq!(world.location_count(), 0);

    assert!(
        world.get_component::<Location>(id).is_none()
    );

    assert_eq!(
        world.entities_at_anchor(location).count(),
        0
    );
}

//-----------------------------------------------------
// Entity Lifetime Consistency
//-----------------------------------------------------

#[test]
fn world_rejects_despawning_unknown_entity() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let location = Location::new(
        level_id,
        Position::new(1, 2),
    );

    let id = world.spawn_entity(
        EntityDefId::new(0),
        location,
    ).unwrap();

    let unknown_id = EntityId::new(
        id.namespace(),
        id.value() + 1,
    );

    assert!(world.despawn_entity(unknown_id).is_none());

    assert_eq!(world.entity_count(), 1);
    assert_eq!(world.location_count(), 1);

    assert_eq!(
        world.get_component::<Location>(id),
        Some(&location)
    );
}

#[test]
fn world_rejects_despawning_foreign_entity() {
    let (mut world_a, level_a) =
        world_with_spawn_test_level();

    let (mut world_b, level_b) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let location_a = Location::new(
        level_a,
        Position::new(1, 2),
    );

    let location_b = Location::new(
        level_b,
        Position::new(1, 2),
    );

    let a = world_a.spawn_entity(
        def_id,
        location_a,
    ).unwrap();

    let b = world_b.spawn_entity(
        def_id,
        location_b,
    ).unwrap();

    assert_eq!(a.value(), b.value());
    assert_ne!(a, b);

    assert!(world_a.despawn_entity(b).is_none());
    assert!(world_b.despawn_entity(a).is_none());

    assert_eq!(world_a.entity_count(), 1);
    assert_eq!(world_b.entity_count(), 1);

    assert_eq!(world_a.location_count(), 1);
    assert_eq!(world_b.location_count(), 1);

    assert_eq!(
        world_a.get_component::<Location>(a),
        Some(&location_a)
    );

    assert_eq!(
        world_b.get_component::<Location>(b),
        Some(&location_b)
    );
}

#[test]
fn despawned_entity_identity_is_never_reused() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let def_id = EntityDefId::new(0);

    let location = Location::new(
        level_id,
        Position::new(1, 2),
    );

    let old_id = world.spawn_entity(
        def_id,
        location,
    ).unwrap();

    assert!(world.despawn_entity(old_id).is_some());

    assert!(world.despawn_entity(old_id).is_none());

    let new_id = world.spawn_entity(
        def_id,
        location,
    ).unwrap();

    assert_ne!(old_id, new_id);

    assert_eq!(
        new_id.value(),
        old_id.value() + 1
    );

    assert!(
        world.get_component::<Location>(old_id).is_none()
    );

    assert!(
        world.despawn_entity(old_id).is_none()
    );

    assert_eq!(
        world.get_component::<Location>(new_id),
        Some(&location)
    );

    assert_eq!(world.entity_count(), 1);
    assert_eq!(world.location_count(), 1);
}

#[test]
fn despawning_preserves_unrelated_entities_and_components() {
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

    assert!(world.despawn_entity(a).is_some());

    assert_eq!(world.entity_count(), 2);
    assert_eq!(world.location_count(), 2);

    assert!(
        world.get_component::<Location>(a).is_none()
    );

    assert_eq!(
        world.get_component::<Location>(b),
        Some(&location_b)
    );

    assert_eq!(
        world.get_component::<Location>(c),
        Some(&location_c)
    );

    let remaining: Vec<_> = world
        .query::<Location>()
        .collect();

    assert_eq!(
        remaining,
        vec![
            (b, &location_b),
            (c, &location_c),
        ]
    );

    assert_eq!(world.entities_on_level(level_a).count(), 1);
    assert_eq!(world.entities_on_level(level_b).count(), 1);

    assert_eq!(
        world.entities_at_anchor(location_a).count(),
        0
    );
}
