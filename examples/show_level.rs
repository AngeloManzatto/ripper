//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::PathBuf;
use std::process;
use std::sync::Arc;

use ripper::ripper::core::error::format_errors;
use ripper::ripper::loader::load_registry::load_registry;
use ripper::ripper::render::paint::paint_level;
use ripper::ripper::render::terminal::frame_to_ansi;
use ripper::ripper::world::level::Level;

//-----------------------------------------------------
// Layout
//-----------------------------------------------------

const LAYOUT: &str = "\
##########
#........#
#..####..#
#..#..#..#
#........#
##########";

//-----------------------------------------------------
// Main
//-----------------------------------------------------

fn main() {

    let packs = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/packs");

    let registry = match load_registry(&packs) {
        Ok(registry) => Arc::new(registry),
        Err(errors) => {
            eprintln!("{}", format_errors(&errors));
            process::exit(1);
        }
    };

    let level = match Level::from_layout(LAYOUT, registry) {
        Ok(level) => level,
        Err(errors) => {
            eprintln!("{:?}", errors);
            process::exit(1);
        }
    };

    println!("{}", frame_to_ansi(&paint_level(&level)));
}
