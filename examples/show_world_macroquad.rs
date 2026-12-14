//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::PathBuf;
use std::process;
use std::sync::Arc;

use macroquad::prelude::*;

use ripper::ripper::content::defs::entity::EntityDef;

use ripper::ripper::core::error::format_errors;
use ripper::ripper::core::position::Position;

use ripper::ripper::loader::load_registry::load_registry;

use ripper::ripper::render::frame::Frame;
use ripper::ripper::render::paint::paint_world_level;

use ripper::ripper::world::components::location::Location;
use ripper::ripper::world::level::Level;
use ripper::ripper::world::world::World;

//-----------------------------------------------------
// Layout
//-----------------------------------------------------

const LAYOUT: &str = "\
####################
#..................#
#..####............#
#..#..#....####....#
#..#..#....#..#....#
#..........#..#....#
#..........####....#
#..................#
#.....####.........#
#..................#
####################";

const CELL: f32 = 40.0;
const FONT_SIZE: u16 = 32;

//-----------------------------------------------------
// Initial Entities
//-----------------------------------------------------

// Names refer to the existing content pack.
// Coordinates are (row, col), representing the top-left anchor.
const SPAWNS: [(&str, usize, usize); 5] = [
    ("base:player", 7, 2),
    ("base:goblin", 1, 10),
    ("base:goblin", 4, 8),
    ("base:goblin", 7, 15),
    ("base:goblin", 9, 12),
];

//-----------------------------------------------------
// Draw Frame
//-----------------------------------------------------

fn draw_frame(frame: &Frame) {
    for row in 0..frame.height() {
        for col in 0..frame.width() {
            let position = Position::new(row, col);

            let cell = frame
                .get(position)
                .expect("cell inside frame must exist");

            let x = col as f32 * CELL;
            let y = row as f32 * CELL;

            draw_rectangle(
                x,
                y,
                CELL,
                CELL,
                Color::from_rgba(
                    cell.bg_color.r,
                    cell.bg_color.g,
                    cell.bg_color.b,
                    255,
                ),
            );

            if cell.glyph != ' ' {
                let text = cell.glyph.to_string();

                let size = measure_text(
                    &text,
                    None,
                    FONT_SIZE,
                    1.0,
                );

                draw_text(
                    &text,
                    x + (CELL - size.width) / 2.0,
                    y + (CELL - size.height) / 2.0 + size.offset_y,
                    FONT_SIZE as f32,
                    Color::from_rgba(
                        cell.fg_color.r,
                        cell.fg_color.g,
                        cell.fg_color.b,
                        255,
                    ),
                );
            }
        }
    }
}

//-----------------------------------------------------
// Main
//-----------------------------------------------------

#[macroquad::main("RIPPER - World Demo")]
async fn main() {
    let packs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("packs");

    let registry = match load_registry(&packs) {
        Ok(registry) => Arc::new(registry),

        Err(errors) => {
            eprintln!("{}", format_errors(&errors));
            process::exit(1);
        }
    };

    let level = Level::from_layout(
        LAYOUT,
        Arc::clone(&registry),
    ).expect("demo level must have a valid layout");

    let mut world = World::new(registry);

    let level_id = world
        .add_level(level)
        .expect("demo level must be accepted");

    for (name, row, col) in SPAWNS {
        let def_id = world.registry()
            .id_of::<EntityDef>(name)
            .unwrap_or_else(|| {
                panic!("missing demo entity definition: {name}")
            });

        let location = Location::new(
            level_id,
            Position::new(row, col),
        );

        world.spawn_entity(def_id, location)
            .expect("demo entity placement must be valid");
    }

    // Static demonstration: no simulation updates yet.
    let frame = paint_world_level(
        &world,
        level_id,
    ).expect("demo level must exist");

    println!(
        "Player: {:?}",
        frame.get(Position::new(7, 2))
    );

    println!(
        "Goblin: {:?}",
        frame.get(Position::new(1, 10))
    );

    request_new_screen_size(
        frame.width() as f32 * CELL,
        frame.height() as f32 * CELL,
    );

    loop {
        clear_background(BLACK);

        draw_frame(&frame);

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        next_frame().await;
    }
}
