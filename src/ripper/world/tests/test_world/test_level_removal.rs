//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;
use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::LevelId;
use crate::ripper::world::world::LevelRemoveError;
use crate::ripper::world::world::PlacementError;
use crate::ripper::world::world::SpawnError;

use super::fixture::{
    world_with_spawn_test_level,
    world_with_two_spawn_test_levels,
};

//-----------------------------------------------------
// Level Removal
//-----------------------------------------------------

#[test]
fn world_can_remove_empty_level() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    assert_eq!(world.level_count(), 1);

    let removed = world
        .remove_level(level_id)
        .unwrap();

    assert_eq!(world.level_count(), 0);
    assert!(world.get_level(level_id).is_none());

    assert_eq!(removed.terrain().height(), 2);
    assert_eq!(removed.terrain().width(), 3);
}

#[test]
fn world_rejects_removing_occupied_level() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let location = Location::new(
        level_id,
        Position::new(1, 2),
    );

    let entity_id = world.spawn_entity(
        EntityDefId::new(0),
        location,
    ).unwrap();

    let error = world
        .remove_level(level_id)
        .unwrap_err();

    assert_eq!(
        error,
        LevelRemoveError::OccupiedLevel(level_id)
    );

    assert_eq!(world.level_count(), 1);
    assert_eq!(world.entity_count(), 1);
    assert_eq!(world.location_count(), 1);

    assert!(world.get_level(level_id).is_some());

    assert_eq!(
        world.get_component::<Location>(entity_id),
        Some(&location)
    );
}

//-----------------------------------------------------
// Level Lifetime Consistency
//-----------------------------------------------------

#[test]
fn world_rejects_removing_unknown_level() {
    let (mut world, level_id) =
        world_with_spawn_test_level();

    let unknown_id = LevelId::new(
        level_id.namespace(),
        level_id.value() + 1,
    );

    let error = world
        .remove_level(unknown_id)
        .unwrap_err();

    assert_eq!(
        error,
        LevelRemoveError::UnknownLevel(unknown_id)
    );

    assert_eq!(world.level_count(), 1);
    assert!(world.get_level(level_id).is_some());
}

#[test]
fn world_rejects_removing_foreign_level() {
    let (mut world_a, level_a) =
        world_with_spawn_test_level();

    let (mut world_b, level_b) =
        world_with_spawn_test_level();

    assert_eq!(level_a.value(), level_b.value());
    assert_ne!(level_a, level_b);

    assert_eq!(
        world_a.remove_level(level_b).unwrap_err(),
        LevelRemoveError::UnknownLevel(level_b)
    );

    assert_eq!(
        world_b.remove_level(level_a).unwrap_err(),
        LevelRemoveError::UnknownLevel(level_a)
    );

    assert_eq!(world_a.level_count(), 1);
    assert_eq!(world_b.level_count(), 1);

    assert!(world_a.get_level(level_a).is_some());
    assert!(world_b.get_level(level_b).is_some());
}

#[test]
fn world_can_remove_level_after_despawning_its_entities() {
    let (mut world, level_a, level_b) =
        world_with_two_spawn_test_levels();

    let def_id = EntityDefId::new(0);

    let location_a = Location::new(
        level_a,
        Position::new(1, 2),
    );

    let location_b = Location::new(
        level_b,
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

    assert_eq!(
        world.remove_level(level_a).unwrap_err(),
        LevelRemoveError::OccupiedLevel(level_a)
    );

    assert!(world.despawn_entity(a).is_some());

    assert!(world.remove_level(level_a).is_ok());

    assert_eq!(world.level_count(), 1);
    assert_eq!(world.entity_count(), 1);
    assert_eq!(world.location_count(), 1);

    assert!(world.get_level(level_a).is_none());
    assert!(world.get_level(level_b).is_some());

    assert!(
        world.get_component::<Location>(a).is_none()
    );

    assert_eq!(
        world.get_component::<Location>(b),
        Some(&location_b)
    );

    assert_eq!(
        world.entities_on_level(level_b).count(),
        1
    );
}

#[test]
fn removed_level_identity_is_never_reused() {
    let (mut world, old_id) =
        world_with_spawn_test_level();

    let removed = world
        .remove_level(old_id)
        .unwrap();

    let new_id = world
        .add_level(removed)
        .unwrap();

    assert_ne!(old_id, new_id);

    assert_eq!(
        new_id.value(),
        old_id.value() + 1
    );

    assert!(world.get_level(old_id).is_none());
    assert!(world.get_level(new_id).is_some());

    assert_eq!(
        world.remove_level(old_id).unwrap_err(),
        LevelRemoveError::UnknownLevel(old_id)
    );

    let old_location = Location::new(
        old_id,
        Position::new(1, 2),
    );

    assert_eq!(
        world.spawn_entity(
            EntityDefId::new(0),
            old_location,
        ),
        Err(SpawnError::InvalidPlacement(
            PlacementError::UnknownLevel(old_id)
        ))
    );

    let new_location = Location::new(
        new_id,
        Position::new(1, 2),
    );

    let entity_id = world.spawn_entity(
        EntityDefId::new(0),
        new_location,
    ).unwrap();

    assert_eq!(
        world.get_component::<Location>(entity_id),
        Some(&new_location)
    );

    assert_eq!(world.level_count(), 1);

    assert_eq!(
        world.entities_on_level(old_id).count(),
        0
    );

    assert_eq!(
        world.entities_on_level(new_id).count(),
        1
    );
}
