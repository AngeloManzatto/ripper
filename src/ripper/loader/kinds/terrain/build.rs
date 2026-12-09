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

    // Construct validated colors.
    let fg_color = Color::from_hex(&raw.fg_color)
        .expect("validated terrain foreground color");

    let bg_color = Color::from_hex(&raw.bg_color)
        .expect("validated terrain background color");

    // Construct validated glyph.
    let glyph = raw.glyph.map(|text| {
        text.chars()
            .next()
            .expect("validated terrain glyph")
    });

    Some(TerrainDef {
        id,
        glyph,
        fg_color,
        bg_color,
        walkable: raw.walkable,
        transparent: raw.transparent,
    })
}