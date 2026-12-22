//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::content::{Registry, RegistryDefs};
use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::sprite::SpriteCell;

use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;

use crate::ripper::test_support::{empty, wall};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::LevelId;
use crate::ripper::world::level::Level;
use crate::ripper::world::world::World;

use crate::ripper::world::spatial::index::
    build_solid_index;

use crate::ripper::world::spatial::movement::
    assess_movement;

//-----------------------------------------------------
// Test fixture
//-----------------------------------------------------

fn spawn_geometry_test_world() -> (World, LevelId) {
    let mut collision = Grid::new(2, 1, false);

    *collision.get_mut(Position::new(0, 0)).unwrap() = true;

    let registry = Arc::new(Registry::new(RegistryDefs {
        terrains: vec![empty(), wall()],
        entities: vec![
            EntityDef::new(
                String::from("test:solid"),
                1,
                Grid::new(2, 1, SpriteCell::default()),
                Grid::new(2, 1, true),
            ),
            EntityDef::new(
                String::from("test:overhang"),
                1,
                Grid::new(2, 1, SpriteCell::default()),
                collision,
            ),
        ],
        ..Default::default()
    }));

    let level = Level::from_layout(
        "#...\n....",
        Arc::clone(&registry),
    )
    .unwrap();

    let mut world = World::new(registry);
    let level_id = world.add_level(level).unwrap();

    (world, level_id)
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn spawn_accepts_non_solid_overhang() {
    let (mut world, level) = spawn_geometry_test_world();

    let def_id = world.registry()
        .id_of::<EntityDef>("test:overhang")
        .unwrap();

    let position = Position::new(1, 3);

    let entity = world.spawn_entity(
        def_id,
        Location::new(level, position),
    )
    .unwrap();

    let (indexed_level, cells) = world
        .solid_index()
        .footprint_of(entity)
        .unwrap();

    assert_eq!(indexed_level, level);
    assert_eq!(cells, &[position]);

    assert_eq!(
        world.solid_index(),
        &build_solid_index(&world).unwrap()
    );
}

#[test]
fn spawn_does_not_enforce_terrain_walkability() {
    let (mut world, level) = spawn_geometry_test_world();

    let def_id = world.registry()
        .id_of::<EntityDef>("test:solid")
        .unwrap();

    let location = Location::new(
        level,
        Position::new(0, 0),
    );

    let entity = world.spawn_entity(
        def_id,
        location,
    )
    .unwrap();

    let (indexed_level, cells) = world
        .solid_index()
        .footprint_of(entity)
        .unwrap();

    assert_eq!(indexed_level, level);

    assert_eq!(
        cells,
        &[
            Position::new(0, 0),
            Position::new(0, 1),
        ]
    );

    assert_eq!(
        world.solid_index(),
        &build_solid_index(&world).unwrap()
    );
}

#[test]
fn relocation_does_not_enforce_terrain_walkability() {
    let (mut world, level) = spawn_geometry_test_world();

    let def_id = world.registry()
        .id_of::<EntityDef>("test:solid")
        .unwrap();

    let origin = Location::new(
        level,
        Position::new(1, 0),
    );

    let entity = world
        .spawn_entity(def_id, origin)
        .unwrap();

    let destination = Location::new(
        level,
        Position::new(0, 0),
    );

    let assessment = assess_movement(
        &world,
        entity,
        destination,
    )
    .unwrap();

    assert_eq!(
        assessment.destination.terrain_obstructions.len(),
        1
    );

    assert_eq!(
        assessment.destination.terrain_obstructions[0].position,
        Position::new(0, 0)
    );

    // Assessment reports the obstruction, but the
    // World relocation primitive does not forbid it.
    world.relocate_entity(entity, destination).unwrap();

    assert_eq!(
        world.get_component::<Location>(entity),
        Some(&destination)
    );

    assert_eq!(
        world.solid_index(),
        &build_solid_index(&world).unwrap()
    );
}