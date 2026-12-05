//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::sprite::SpriteCell;
use crate::ripper::core::color::Color;
use crate::ripper::core::error::FileError;
use crate::ripper::core::file::parse_json;
use crate::ripper::core::grid::Grid;

use super::check::validate_entity;
use super::raw::{EMPTY_CELL, EntityRaw, PaletteEntryRaw, SOLID_CELL};

//-----------------------------------------------------
// Sprite cell
//-----------------------------------------------------

// The checks have already passed, so the colours cannot fail to read.
// `?` on an Option returns None early, the way `?` on a Result returns the error.
fn sprite_cell(entry: &PaletteEntryRaw) -> Option<SpriteCell> {
    match entry {
        PaletteEntryRaw::Solid(color) => {
            let bg_color = Color::from_hex(color)?;
            Some(SpriteCell {
                glyph: None,
                fg_color: None,
                bg_color: Some(bg_color),
            })
        }
        PaletteEntryRaw::Cell(cell) => {
            let fg_color = Color::from_hex(&cell.fg_color)?;
            let bg_color = match &cell.bg_color {
                Some(text) => Some(Color::from_hex(text)?),
                None => None,
            };
            let glyph = cell.glyph.chars().next();
            Some(SpriteCell {
                glyph,
                fg_color: Some(fg_color),
                bg_color,
            })
        }
    }
}

//-----------------------------------------------------
// Build sprite
//-----------------------------------------------------

fn build_sprite(raw: &EntityRaw, width: usize, height: usize) -> Option<Grid<SpriteCell>> {
    let mut sprite = Grid::new(width, height, SpriteCell::default());

    for (row_index, row) in raw.render.rows.iter().enumerate() {
        for (column_index, letter) in row.chars().enumerate() {
            if letter == EMPTY_CELL {
                continue;
            }

            let entry = raw.render.palette.get(&letter.to_string())?;
            let cell = sprite_cell(entry)?;

            if let Some(slot) = sprite.get_mut((row_index, column_index)) {
                *slot = cell;
            }
        }
    }

    Some(sprite)
}

//-----------------------------------------------------
// Build collision
//-----------------------------------------------------

// A missing collision means nothing is solid.
fn build_collision(raw: &EntityRaw, width: usize, height: usize) -> Grid<bool> {
    let mut collision = Grid::new(width, height, false);

    if let Some(lines) = &raw.collision {
        for (row_index, line) in lines.iter().enumerate() {
            for (column_index, letter) in line.chars().enumerate() {
                if letter == SOLID_CELL {
                    if let Some(slot) = collision.get_mut((row_index, column_index)) {
                        *slot = true;
                    }
                }
            }
        }
    }

    collision
}

//-----------------------------------------------------
// Build entity
//-----------------------------------------------------

pub fn build_entity(
    text: &str,
    id: String,
    path: &Path,
    errors: &mut Vec<FileError>,
) -> Option<EntityDef> {
    let raw: EntityRaw = match parse_json(text, path) {
        Ok(raw) => raw,
        Err(error) => {
            errors.push(error);
            return None;
        }
    };

    let before = errors.len();

    // Validate entity
    validate_entity(&raw, path, errors);

    if errors.len() > before {
        return None;
    }

    // The checks passed: there is at least one row, and every row has the same width.
    let width = raw.render.rows[0].chars().count();
    let height = raw.render.rows.len();

    let sprite = build_sprite(&raw, width, height)?;
    let collision = build_collision(&raw, width, height);

    Some(EntityDef::new(id, raw.render.layer, sprite, collision))
}
