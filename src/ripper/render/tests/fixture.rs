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

use crate::ripper::world::ids::LevelId;
use crate::ripper::world::level::Level;
use crate::ripper::world::world::World;

use crate::ripper::test_support::{empty, wall};

//-----------------------------------------------------
// Test Helpers
//-----------------------------------------------------

fn entity_definition(
    name: &str,
    layer: u8,
    glyph: char,
) -> EntityDef {
    EntityDef::new(
        String::from(name),
        layer,
        Grid::new(
            1,
            1,
            SpriteCell {
                glyph: Some(glyph),
                ..Default::default()
            },
        ),
        Grid::new(1, 1, false),
    )
}

pub(super) fn world_with_paint_levels()
    -> (World, LevelId, LevelId)
{
    let registry = Arc::new(Registry::new(RegistryDefs {
        terrains: vec![empty(), wall()],

        entities: vec![
            entity_definition("test:a", 1, 'A'),
            entity_definition("test:b", 1, 'B'),
            entity_definition("test:high", 5, 'H'),
        ],

        ..Default::default()
    }));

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