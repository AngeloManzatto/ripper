//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeMap;
use std::path::Path;

use crate::ripper::core::error::FileError;
use crate::ripper::packs::check::{check_color, check_format_version, check_glyph};

use super::raw::{EMPTY_CELL, EntityRaw, PaletteEntryRaw, SOLID_CELL};

//-----------------------------------------------------
// Globals
//-----------------------------------------------------

const MAX_LAYER: u8 = 2;

//-----------------------------------------------------
// Checks
//-----------------------------------------------------

fn check_layer(layer: u8, path: &Path, errors: &mut Vec<FileError>) {
    if layer > MAX_LAYER {
        errors.push(FileError::new(
            path.to_path_buf(),
            format!("layer {layer} is not allowed: use 0 to {MAX_LAYER}"),
        ));
    }
}

fn check_rows(rows: &[String], path: &Path, errors: &mut Vec<FileError>) {
    if rows.is_empty() {
        errors.push(FileError::new(
            path.to_path_buf(),
            String::from("render.rows needs at least one row"),
        ));
        return;
    }

    let width = rows[0].chars().count();
    if width == 0 {
        errors.push(FileError::new(
            path.to_path_buf(),
            String::from("row 1 is empty"),
        ));
    }

    for (index, row) in rows.iter().enumerate().skip(1) {
        let row_width = row.chars().count();
        if row_width != width {
            errors.push(FileError::new(
                path.to_path_buf(),
                format!(
                    "row {} is {row_width} wide, but row 1 is {width} wide",
                    index + 1
                ),
            ));
        }
    }
}

fn check_rows_use_palette(
    rows: &[String],
    palette: &BTreeMap<String, PaletteEntryRaw>,
    path: &Path,
    errors: &mut Vec<FileError>,
) {
    let mut reported: Vec<char> = Vec::new();

    for (row_index, row) in rows.iter().enumerate() {
        for (column_index, letter) in row.chars().enumerate() {
            if letter == EMPTY_CELL || reported.contains(&letter) {
                continue;
            }
            if !palette.contains_key(&letter.to_string()) {
                reported.push(letter);
                errors.push(FileError::new(
                    path.to_path_buf(),
                    format!(
                        "row {}, column {}: `{letter}` is not in the palette",
                        row_index + 1,
                        column_index + 1
                    ),
                ));
            }
        }
    }
}

fn check_palette_key(key: &str, path: &Path, errors: &mut Vec<FileError>) {
    let mut chars = key.chars();
    let first = chars.next();
    let second = chars.next();

    match (first, second) {
        (Some(letter), None) => {
            if letter.is_whitespace() || letter.is_control() {
                errors.push(FileError::new(
                    path.to_path_buf(),
                    format!("the palette key {key:?} must be a visible character"),
                ));
            } else if letter == EMPTY_CELL {
                errors.push(FileError::new(
                    path.to_path_buf(),
                    format!(
                        "the palette key `{EMPTY_CELL}` is not allowed: it means an empty cell"
                    ),
                ));
            }
        }
        _ => {
            errors.push(FileError::new(
                path.to_path_buf(),
                format!("the palette key {key:?} must be exactly one character"),
            ));
        }
    }
}

fn check_palette(
    palette: &BTreeMap<String, PaletteEntryRaw>,
    path: &Path,
    errors: &mut Vec<FileError>,
) {
    for (key, entry) in palette {
        check_palette_key(key, path, errors);

        match entry {
            PaletteEntryRaw::Solid(color) => {
                check_color(&format!("palette `{key}`"), color, path, errors);
            }
            PaletteEntryRaw::Cell(cell) => {
                check_glyph(&Some(cell.glyph.clone()), path, errors);
                check_color(
                    &format!("palette `{key}` fg_color"),
                    &cell.fg_color,
                    path,
                    errors,
                );
                if let Some(bg_color) = &cell.bg_color {
                    check_color(&format!("palette `{key}` bg_color"), bg_color, path, errors);
                }
            }
        }
    }
}

fn check_collision(
    collision: &Option<Vec<String>>,
    rows: &[String],
    path: &Path,
    errors: &mut Vec<FileError>,
) {
    let lines = match collision {
        Some(lines) => lines,
        None => return,
    };
    if rows.is_empty() {
        return;
    }

    if lines.len() != rows.len() {
        errors.push(FileError::new(
            path.to_path_buf(),
            format!(
                "collision has {} rows, but render.rows has {}",
                lines.len(),
                rows.len()
            ),
        ));
    }

    let width = rows[0].chars().count();
    let mut reported: Vec<char> = Vec::new();

    for (row_index, line) in lines.iter().enumerate() {
        let line_width = line.chars().count();
        if line_width != width {
            errors.push(FileError::new(
                path.to_path_buf(),
                format!(
                    "collision row {} is {line_width} wide, but the sprite is {width} wide",
                    row_index + 1
                ),
            ));
        }

        for (column_index, letter) in line.chars().enumerate() {
            let allowed = letter == SOLID_CELL || letter == EMPTY_CELL;
            if !allowed && !reported.contains(&letter) {
                reported.push(letter);
                errors.push(FileError::new(
                    path.to_path_buf(),
                    format!(
                        "collision row {}, column {}: `{letter}` must be `{SOLID_CELL}` or `{EMPTY_CELL}`",
                        row_index + 1,
                        column_index + 1
                    ),
                ));
            }
        }
    }
}

//-----------------------------------------------------
// Validate
//-----------------------------------------------------

pub fn validate_entity(raw: &EntityRaw, path: &Path, errors: &mut Vec<FileError>) {
    check_format_version(raw.format_version, path, errors);
    check_layer(raw.render.layer, path, errors);
    check_rows(&raw.render.rows, path, errors);
    check_palette(&raw.render.palette, path, errors);
    check_rows_use_palette(&raw.render.rows, &raw.render.palette, path, errors);
    check_collision(&raw.collision, &raw.render.rows, path, errors);
}
