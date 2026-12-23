//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::test_support::{base_registry, empty, wall};

use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::sprite::SpriteCell;

use crate::ripper::content::{Registry, RegistryDefs};
use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::{EntityId, LevelId};
use crate::ripper::world::level::Level;
use crate::ripper::world::world::World;

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

pub fn create_level(layout: &str) -> Level {
    Level::from_layout(layout, Arc::new(base_registry())).unwrap()
}

//-----------------------------------------------------
// Entity overlap test helpers
//-----------------------------------------------------

pub fn overlap_test_world() -> (World, LevelId, LevelId) {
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
                String::from("test:plate"),
                1,
                Grid::new(1, 1, SpriteCell::default()),
                Grid::new(1, 1, false),
            ),
        ],

        ..Default::default()
    }));

    let mut world = World::new(Arc::clone(&registry));

    let a = Level::from_layout("....\n....\n....", Arc::clone(&registry)).unwrap();

    let b = Level::from_layout("....\n....\n....", Arc::clone(&registry)).unwrap();

    let level_a = world.add_level(a).unwrap();
    let level_b = world.add_level(b).unwrap();

    (world, level_a, level_b)
}

pub fn spawn_overlap_entity(
    world: &mut World,
    level_id: LevelId,
    position: Position,
    name: &str,
) -> EntityId {
    let def_id = world.registry().id_of::<EntityDef>(name).unwrap();

    world
        .spawn_entity(def_id, Location::new(level_id, position))
        .unwrap()
}
