//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::Registry;
use crate::ripper::content::ids::TerrainDefId;
use crate::ripper::content::sprite::SpriteCell;
use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;
use crate::ripper::world::ids::LevelId;
use crate::ripper::world::level::Level;
use crate::ripper::world::world::World;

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
            let id = grid
                .get(Position::new(row, col))
                .expect("cell inside the grid");
            let terrain = registry.get(*id);

            let glyph = terrain.glyph.unwrap_or(' ');
            let cell = Cell::new(glyph, terrain.fg_color, terrain.bg_color);

            *frame
                .get_mut(Position::new(row, col))
                .expect("cell inside the frame") = cell;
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

//-----------------------------------------------------
// Paint Sprite
//-----------------------------------------------------

/// Paints a sprite into a frame using its top-left anchor.
///
/// Sprite cells outside the frame are clipped.
/// Transparent channels preserve the underlying cell.
pub fn paint_sprite(frame: &mut Frame, sprite: &Grid<SpriteCell>, anchor: Position) {
    if !frame.in_bounds(anchor) {
        return;
    }

    let width = sprite.width().min(frame.width() - anchor.col);

    let height = sprite.height().min(frame.height() - anchor.row);

    for row in 0..height {
        for col in 0..width {
            let source = Position::new(row, col);

            let target = Position::new(anchor.row + row, anchor.col + col);

            let sprite_cell = sprite.get(source).expect("source must be inside sprite");

            let below = frame.get_mut(target).expect("target must be inside frame");

            *below = paint_cell(sprite_cell, *below);
        }
    }
}

//-----------------------------------------------------
// Sprite to Frame
//-----------------------------------------------------

/// Converts a sprite into a standalone frame with
/// matching dimensions.
///
/// Transparent channels inherit the blank frame's
/// default appearance.
pub fn sprite_to_frame(sprite: &Grid<SpriteCell>) -> Frame {
    let mut frame = blank_frame(
        sprite.width(),
        sprite.height(),
    );

    paint_sprite(
        &mut frame,
        sprite,
        Position::new(0, 0),
    );

    frame
}

//-----------------------------------------------------
// Paint Entities
//-----------------------------------------------------

/// Paints the entities belonging to a particular level.
///
/// Entities are painted in ascending layer order.
/// Equal layers are ordered by local runtime identity.
///
/// Sprite cells outside the frame are clipped.
pub fn paint_entities(frame: &mut Frame, world: &World, level_id: LevelId) {
    let mut entries: Vec<_> = world
        .entities_on_level(level_id)
        .map(|(id, location)| {
            let entity = world.get_entity(id).expect("queried entity must exist");

            let definition = world.registry().get(entity.def_id());

            (id, location.position(), definition)
        })
        .collect();

    entries.sort_unstable_by_key(|(id, _, definition)| (definition.layer(), id.value()));

    for (_, anchor, definition) in entries {
        paint_sprite(frame, definition.sprite(), anchor);
    }
}

//-----------------------------------------------------
// Paint World Level
//-----------------------------------------------------

/// Produces a complete frame of a World level.
///
/// Terrain is painted first, followed by the entities
/// located on that level.
///
/// Returns None if the level does not exist.
pub fn paint_world_level(world: &World, level_id: LevelId) -> Option<Frame> {
    let level = world.get_level(level_id)?;

    let mut frame = paint_level(level);

    paint_entities(&mut frame, world, level_id);

    Some(frame)
}
