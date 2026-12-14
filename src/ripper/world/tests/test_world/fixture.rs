//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;
use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::sprite::SpriteCell;
use crate::ripper::content::Registry;
use crate::ripper::content::RegistryDefs;
use crate::ripper::core::grid::Grid;
use crate::ripper::test_support::base_registry;
use crate::ripper::test_support::empty;
use crate::ripper::test_support::wall;
use crate::ripper::world::ids::LevelId;
use crate::ripper::world::level::Level;
use crate::ripper::world::world::World;

//-----------------------------------------------------
// Placement test helpers
//-----------------------------------------------------

pub(super) fn world_with_placement_test_level() -> (World, LevelId) {
    let registry = Arc::new(base_registry());

    let mut world = World::new(Arc::clone(&registry));

    let level = Level::from_layout(
        "#..\n...",
        registry,
    ).unwrap();

    let level_id = world.add_level(level).unwrap();

    (world, level_id)
}

//-----------------------------------------------------
// Entity definition validation helpers
//-----------------------------------------------------

pub(super) fn world_with_entity_definition() -> World {
    let registry = Arc::new(Registry::new(RegistryDefs {
        entities: vec![EntityDef::new(
            String::from("test:goblin"),
            1,
            Grid::new(1, 1, SpriteCell::default()),
            Grid::new(1, 1, true),
        )],
        ..Default::default()
    }));

    World::new(registry)
}

//-----------------------------------------------------
// Spawning test helpers
//-----------------------------------------------------

fn spawn_test_registry() -> Arc<Registry> {
    Arc::new(Registry::new(RegistryDefs {
        terrains: vec![empty(), wall()],

        entities: vec![
            EntityDef::new(
                String::from("test:goblin"),
                1,
                Grid::new(1, 1, SpriteCell::default()),
                Grid::new(1, 1, true),
            ),
        ],

        ..Default::default()
    }))
}

pub(super) fn world_with_spawn_test_level() -> (World, LevelId) {
    let registry = spawn_test_registry();

    let level = Level::from_layout(
        "#..\n...",
        Arc::clone(&registry),
    ).unwrap();

    let mut world = World::new(registry);

    let level_id = world.add_level(level).unwrap();

    (world, level_id)
}

pub(super) fn world_with_two_spawn_test_levels()
    -> (World, LevelId, LevelId)
{
    let registry = spawn_test_registry();

    let level_a = Level::from_layout(
        "#..\n...",
        Arc::clone(&registry),
    ).unwrap();

    let level_b = Level::from_layout(
        "#..\n...",
        Arc::clone(&registry),
    ).unwrap();

    let mut world = World::new(registry);

    let a = world.add_level(level_a).unwrap();
    let b = world.add_level(level_b).unwrap();

    (world, a, b)
}
