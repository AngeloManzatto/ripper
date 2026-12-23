//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::core::error::FileError;
use crate::ripper::core::file::parse_json;

use crate::ripper::content::defs::event::EventDef;

use super::check::validate_event;
use super::raw::EventRaw;

//-----------------------------------------------------
// Build
//-----------------------------------------------------

/// Builds a validated event definition from JSON content.
///
/// Returns None and collects diagnostic errors when
/// deserialization or semantic validation fails.
pub fn build_event(
    text: &str,
    id: String,
    path: &Path,
    errors: &mut Vec<FileError>,
) -> Option<EventDef> {
    let raw: EventRaw = match parse_json(text, path) {
        Ok(raw) => raw,

        Err(error) => {
            errors.push(error);
            return None;
        }
    };

    let schema = validate_event(&raw, path, errors)?;

    Some(EventDef::new(id, schema))
}
