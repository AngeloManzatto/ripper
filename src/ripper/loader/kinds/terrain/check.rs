//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use super::raw::TerrainRaw;

use crate::ripper::core::error::FileError;
use crate::ripper::packs::check::{check_color, check_format_version, check_glyph};

//-----------------------------------------------------
// Validate
//-----------------------------------------------------

pub fn validate_terrain(raw: &TerrainRaw, path: &Path, errors: &mut Vec<FileError>) {
    check_format_version(raw.format_version, path, errors);
    check_glyph(&raw.glyph, path, errors);
    check_color("fg_color", &raw.fg_color, path, errors);
    check_color("bg_color", &raw.bg_color, path, errors);
}
