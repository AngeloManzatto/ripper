//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::PathBuf;

use ripper::ripper::loader::load_registry::load_registry;
use ripper::ripper::core::error::format_errors;

use ripper::ripper::content::defs::entity::EntityDef;
use ripper::ripper::content::defs::terrain::TerrainDef;
use ripper::ripper::content::defs::sound::SoundDef;
use ripper::ripper::content::defs::event::EventDef;
use ripper::ripper::content::defs::action::ActionDef;

use ripper::ripper::content::ids::{
    EntityDefId,
    TerrainDefId,
};

use ripper::ripper::core::position::Position;

use ripper::ripper::core::grid::Grid;

use ripper::ripper::render::frame::{Cell, Frame};
use ripper::ripper::render::paint::sprite_to_frame;
use ripper::ripper::render::terminal::frame_to_ansi;

//-----------------------------------------------------
// Main
//-----------------------------------------------------

fn main() {
    
    let packs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("packs");

    println!("Content path: {}", packs.display());

    let registry = match load_registry(&packs) {
        Ok(registry) => registry,

        Err(errors) => {
            eprintln!("{}", format_errors(&errors));
            return;
        }
    };

    println!("Registry successfully loaded!");

    println!(
        "Terrain definitions: {}",
        registry.table::<TerrainDef>().len(),
    );

    println!(
        "Entity definitions: {}",
        registry.table::<EntityDef>().len(),
    );

    println!(
        "Sound definitions: {}",
        registry.table::<SoundDef>().len(),
    );

    println!(
        "Action definitions: {}",
        registry.table::<ActionDef>().len(),
    );

    println!(
        "Event definitions: {}",
        registry.table::<EventDef>().len(),
    );

    let names = [
        "base:goblin",
        "base:monsters/goblin/fire_goblin",
        "base:monsters/goblin/warrior_goblin",
        "goblin",
        "lab:goblin",
        "base:player",
    ];

    for name in names {
        let id = registry.id_of::<EntityDef>(name);

        println!("{name}: {id:?}");
    }

    let fire_id: EntityDefId = registry
        .id_of("base:monsters/goblin/fire_goblin")
        .unwrap();

    let terrain_id: TerrainDefId = registry
        .id_of("base:empty")
        .unwrap();

    println!("Entity ID:  {fire_id:?}");
    println!("Terrain ID: {terrain_id:?}");

    let fire_goblin = registry.get(fire_id);
    let terrain = registry.get(fire_id);

    println!("Fire goblin: {fire_goblin:#?}");
    println!("Terrain: {terrain:#?}");

    let cell = fire_goblin
        .sprite()
        .get(Position::new(0, 0))
        .unwrap();

    println!("Fire goblin cell: {cell:#?}");

    //---------------------------------
    // Display wall
    //---------------------------------

    let wall_id = registry
    .id_of::<TerrainDef>("base:wall")
    .unwrap();

    let wall = registry.get(wall_id);

    let frame: Frame = Grid::new(
        1,
        1,
        Cell::new(
            wall.glyph.unwrap_or(' '),
            wall.fg_color,
            wall.bg_color,
        ),
    );

    println!("{}", frame_to_ansi(&frame));

    //---------------------------------
    // Display goblin
    //---------------------------------

    let frame = sprite_to_frame(fire_goblin.sprite());

    println!("{}", frame_to_ansi(&frame));

}