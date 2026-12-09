//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::TerrainDefId;
use crate::ripper::content::sprite::SpriteCell;
use crate::ripper::content::Registry;
use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;
use crate::ripper::world::level::Level;

use super::frame::{Cell, Frame, blank_frame};

//-----------------------------------------------------
// Draw terrain
//-----------------------------------------------------

pub fn paint_terrain(frame: &mut Frame, grid: &Grid<TerrainDefId>, registry: &Registry) {
    assert!(
        frame.width() >= grid.width() && frame.height() >= grid.height(),
        "the frame must be at least as large as the terrain grid",
    );

    for row in 0..grid.height() {
        for col in 0..grid.width() {
            let id = grid.get(Position::new(row, col)).expect("cell inside the grid");
            let terrain = registry.get(*id);

            let glyph = terrain.glyph.unwrap_or(' ');
            let cell = Cell::new(glyph, terrain.fg_color, terrain.bg_color);

            *frame.get_mut(Position::new(row, col)).expect("cell inside the frame") = cell;
        }
    }
}

//-----------------------------------------------------
// Paint level
//-----------------------------------------------------

pub fn paint_level(level: &Level) -> Frame {
    // 1. make a blank frame as big as the level's terrain grid
    let grid = level.terrain();
    let height = grid.height();
    let width = grid.width();

    let mut frame = blank_frame(width, height);
    let registry = level.registry();

    // 2. paint the terrain layer into it
    paint_terrain(&mut frame, grid, registry);

    // 3. return the frame
    frame
}

//-----------------------------------------------------
// Paint Cell
//-----------------------------------------------------

pub fn paint_cell(sprite_cell: &SpriteCell, below: Cell) -> Cell {
    // 1. glyph: the sprite's if set, otherwise below.glyph
    let glyph = sprite_cell.glyph.unwrap_or(below.glyph);

    // 2. fg_color: the sprite's if set, otherwise below.fg_color
    let fg_color = sprite_cell.fg_color.unwrap_or(below.fg_color);

    // 3. bg_color: the sprite's if set, otherwise below.bg_color
    let bg_color = sprite_cell.bg_color.unwrap_or(below.bg_color);

    // 4. build the new cell with Cell::new(...)
    Cell::new(glyph, fg_color, bg_color)
}
