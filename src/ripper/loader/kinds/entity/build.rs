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
use crate::ripper::core::position::Position;

use super::check::validate_entity;
use super::raw::{EMPTY_CELL, EntityRaw, PaletteEntryRaw, SOLID_CELL};

//-----------------------------------------------------
// Sprite cell
//-----------------------------------------------------

// Palette entries have already been validated.
// Construction failures indicate internal invariant violations.
fn sprite_cell(entry: &PaletteEntryRaw) -> SpriteCell {
    match entry {

        PaletteEntryRaw::Solid(color) => {
            let bg_color = Color::from_hex(color)
                .expect("validated solid palette color");

            SpriteCell {
                glyph: Some(' '),
                fg_color: None,
                bg_color: Some(bg_color),
            }
        }
       
        PaletteEntryRaw::Cell(cell) => {
            let fg_color = Color::from_hex(&cell.fg_color)
                .expect("validated palette foreground color");

            let bg_color = cell.bg_color.as_ref().map(|text| {
                Color::from_hex(text)
                    .expect("validated palette background color")
            });

            let glyph = cell.glyph.chars().next()
                .expect("validated palette glyph");

            SpriteCell {
                glyph: Some(glyph),
                fg_color: Some(fg_color),
                bg_color,
            }
        }
    }
}

//-----------------------------------------------------
// Build sprite
//-----------------------------------------------------

fn build_sprite(
    raw: &EntityRaw,
    width: usize,
    height: usize,
) -> Grid<SpriteCell> {
    let mut sprite = Grid::new(
        width,
        height,
        SpriteCell::default(),
    );

    for (row_index, row) in raw.render.rows.iter().enumerate() {
        for (column_index, letter) in row.chars().enumerate() {
            if letter == EMPTY_CELL {
                continue;
            }

            let entry = raw.render.palette
                .get(&letter.to_string())
                .expect("validated sprite palette entry");

            let cell = sprite_cell(entry);

            let pos = Position::new(row_index, column_index);

            let slot = sprite.get_mut(pos)
                .expect("validated sprite position");

            *slot = cell;
        }
    }

    sprite
}

//-----------------------------------------------------
// Build collision
//-----------------------------------------------------

// A missing collision means nothing is solid.
fn build_collision(
    raw: &EntityRaw,
    width: usize,
    height: usize,
) -> Grid<bool> {
    let mut collision = Grid::new(width, height, false);

    if let Some(lines) = &raw.collision {
        for (row_index, line) in lines.iter().enumerate() {
            for (column_index, letter) in line.chars().enumerate() {
                if letter == SOLID_CELL {
                    let pos = Position::new(
                        row_index,
                        column_index,
                    );

                    let slot = collision.get_mut(pos)
                        .expect("validated collision position");

                    *slot = true;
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

    // The checks passed: there is at least one row,
    // and every row has the same width.
    let width = raw.render.rows[0].chars().count();
    let height = raw.render.rows.len();

    let sprite = build_sprite(&raw, width, height);
    let collision = build_collision(&raw, width, height);

    Some(EntityDef::new(
        id,
        raw.render.layer,
        sprite,
        collision,
    ))
}