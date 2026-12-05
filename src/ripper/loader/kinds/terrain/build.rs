//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::core::color::Color;
use crate::ripper::core::error::FileError;
use crate::ripper::core::file::parse_json;

use crate::ripper::content::defs::terrain::TerrainDef;

use super::check::validate_terrain;
use super::raw::TerrainRaw;

//-----------------------------------------------------
// Build
//-----------------------------------------------------

pub fn build_terrain(
    text: &str,
    id: String,
    path: &Path,
    errors: &mut Vec<FileError>,
) -> Option<TerrainDef> {
    let raw: TerrainRaw = match parse_json(text, path) {
        Ok(raw) => raw,
        Err(error) => {
            errors.push(error);
            return None;
        }
    };

    let before = errors.len();

    // Validate
    validate_terrain(&raw, path, errors);

    if errors.len() > before {
        return None;
    }

    // The checks above passed, so these conversions cannot fail.
    let fg_color = match Color::from_hex(&raw.fg_color) {
        Some(color) => color,
        None => return None,
    };
    let bg_color = match Color::from_hex(&raw.bg_color) {
        Some(color) => color,
        None => return None,
    };

    // A glyph is a text of exactly one character: take that character.
    let glyph = match raw.glyph {
        Some(text) => text.chars().next(),
        None => None,
    };

    Some(TerrainDef {
        id,
        glyph,
        fg_color,
        bg_color,
        walkable: raw.walkable,
        transparent: raw.transparent,
    })
}
