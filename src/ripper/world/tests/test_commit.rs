//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::sprite::SpriteCell;

use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;
use crate::ripper::test_support::{empty, wall};

use crate::ripper::world::change::{
    RelocationChange,
    WorldChange,
    WorldChangeTarget,
};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::EntityId;
use crate::ripper::world::level::Level;

use crate::ripper::world::spatial::index::build_solid_index;
use crate::ripper::world::spatial::projection::RelocationProjectionError;

use crate::ripper::world::world::{
    World,
    WorldCommitError,
};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn test_world() -> (
    World,
    EntityId,
    EntityId,
    Location,
    Location,
) {
    let registry = Arc::new(
        Registry::new(RegistryDefs {
            terrains: vec![empty(), wall()],
            entities: vec![EntityDef::new(
                String::from("test:actor"),
                1,
                Grid::new(1, 1, SpriteCell::default()),
                Grid::new(1, 1, true),
            )],
            ..Default::default()
        }),
    );

    let def_id = registry
        .id_of::<EntityDef>("test:actor")
        .unwrap();

    let level = Level::from_layout(
        "....",
        Arc::clone(&registry),
    )
    .unwrap();

    let mut world = World::new(registry);

    let level_id = world.add_level(level).unwrap();

    let a = Location::new(
        level_id,
        Position::new(0, 0),
    );

    let b = Location::new(
        level_id,
        Position::new(0, 1),
    );

    let first = world.spawn_entity(def_id, a).unwrap();
    let second = world.spawn_entity(def_id, b).unwrap();

    (world, first, second, a, b)
}

fn relocation(
    entity: EntityId,
    origin: Location,
    destination: Location,
) -> WorldChange {
    WorldChange::RelocateEntity(
        RelocationChange::new(
            entity,
            origin,
            destination,
        )
        .unwrap(),
    )
}

#[test]
fn commit_changes_applies_position_swap() {
    let (mut world, first, second, a, b) =
        test_world();

    let changes = [
        relocation(first, a, b),
        relocation(second, b, a),
    ];

    world.commit_changes(&changes).unwrap();

    assert_eq!(
        world.get_component::<Location>(first),
        Some(&b),
    );

    assert_eq!(
        world.get_component::<Location>(second),
        Some(&a),
    );

    assert_eq!(
        world.solid_index(),
        &build_solid_index(&world).unwrap(),
    );

    assert_eq!(
        world.solid_index()
            .entities_at(a.level_id(), a.position())
            .collect::<Vec<_>>(),
        vec![second],
    );
}

#[test]
fn commit_changes_preserves_world_on_invalid_destination() {
    let (mut world, first, second, a, b) =
        test_world();

    let before_index = build_solid_index(&world).unwrap();

    let invalid = Location::new(
        b.level_id(),
        Position::new(0, 10),
    );

    let changes = [
        relocation(first, a, b),
        relocation(second, b, invalid),
    ];

    let result = world.commit_changes(&changes);

    assert!(matches!(
        result,
        Err(WorldCommitError::Projection {
            entity_id,
            error: RelocationProjectionError::InvalidDestination(_),
        }) if entity_id == second
    ));

    assert_eq!(
        world.get_component::<Location>(first),
        Some(&a),
    );

    assert_eq!(
        world.get_component::<Location>(second),
        Some(&b),
    );

    assert_eq!(
        world.solid_index(),
        &before_index,
    );
}

#[test]
fn commit_changes_preserves_world_on_stale_origin() {
    let (mut world, first, second, a, b) =
        test_world();

    let before_index = build_solid_index(&world).unwrap();

    let c = Location::new(
        a.level_id(),
        Position::new(0, 2),
    );

    let changes = [
        relocation(first, a, b),
        relocation(second, a, c),
    ];

    let result = world.commit_changes(&changes);

    assert_eq!(
        result,
        Err(WorldCommitError::Projection {
            entity_id: second,
            error: RelocationProjectionError::StaleOrigin {
                entity_id: second,
                expected: a,
                actual: b,
            },
        }),
    );

    assert_eq!(
        world.get_component::<Location>(first),
        Some(&a),
    );

    assert_eq!(
        world.get_component::<Location>(second),
        Some(&b),
    );

    assert_eq!(
        world.solid_index(),
        &before_index,
    );
}

#[test]
fn commit_changes_rejects_duplicate_write_targets() {
    let (mut world, first, _, a, b) =
        test_world();

    let before_index = build_solid_index(&world).unwrap();

    let c = Location::new(
        a.level_id(),
        Position::new(0, 2),
    );

    let changes = [
        relocation(first, a, b),
        relocation(first, a, c),
    ];

    let result = world.commit_changes(&changes);

    assert_eq!(
        result,
        Err(WorldCommitError::DuplicateWriteTarget(
            WorldChangeTarget::EntityLocation(first),
        )),
    );

    assert_eq!(
        world.get_component::<Location>(first),
        Some(&a),
    );

    assert_eq!(
        world.solid_index(),
        &before_index,
    );
}

