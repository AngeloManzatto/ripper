//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use super::SUPPORTED_FORMAT_VERSION;

use crate::ripper::core::color::Color;
use crate::ripper::core::error::FileError;

//-----------------------------------------------------
// Check format version
//-----------------------------------------------------

pub fn check_format_version(version: Option<u32>, path: &Path, errors: &mut Vec<FileError>) {
    if let Some(version) = version {
        if version != SUPPORTED_FORMAT_VERSION {
            errors.push(FileError::new(
                path.to_path_buf(),
                format!(
                    "format_version {version} is not supported (this engine reads version {SUPPORTED_FORMAT_VERSION})"
                ),
            ));
        }
    }
}

//-----------------------------------------------------
// Check name characters
//-----------------------------------------------------

pub fn check_name_characters(name: &str, path: &Path, errors: &mut Vec<FileError>) {
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');

    if !valid {
        errors.push(FileError::new(
            path.to_path_buf(),
            format!("the name `{name}` may only use a-z, 0-9 and _"),
        ));
    }
}

//-----------------------------------------------------
// Check glyph
//-----------------------------------------------------

pub fn check_glyph(glyph: &Option<String>, path: &Path, errors: &mut Vec<FileError>) {
    if let Some(glyph) = glyph {
        let mut chars = glyph.chars();

        let first_char = chars.next();
        let second_char = chars.next();

        // Validate for a single char only
        let valid = match (first_char, second_char) {
            (Some(c), None) => !c.is_whitespace() && !c.is_control(),
            _ => false,
        };

        if !valid {
            errors.push(FileError::new(
                path.to_path_buf(),
                format!("the glyph {glyph:?} must be exactly one visible character"),
            ));
        }
    }
}

//-----------------------------------------------------
// Check color
//-----------------------------------------------------

pub fn check_color(field: &str, text: &str, path: &Path, errors: &mut Vec<FileError>) {
    if Color::from_hex(text).is_none() {
        errors.push(FileError::new(
            path.to_path_buf(),
            format!("{field} {text:?} must look like `#rrggbb` (a # and six hex digits)"),
        ));
    }
}
