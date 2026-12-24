//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::core::error::FileError;
use crate::ripper::core::file::parse_json;

use crate::ripper::content::defs::action::ActionDef;

use super::check::validate_action;
use super::raw::ActionRaw;

//-----------------------------------------------------
// Build
//-----------------------------------------------------

/// Builds a validated action definition from JSON content.
///
/// Returns None and collects diagnostic errors when
/// deserialization or semantic validation fails.
pub fn build_action(
    text: &str,
    id: String,
    path: &Path,
    errors: &mut Vec<FileError>,
) -> Option<ActionDef> {
    let raw: ActionRaw = match parse_json(text, path) {
        Ok(raw) => raw,

        Err(error) => {
            errors.push(error);
            return None;
        }
    };

    let schema = validate_action(&raw, path, errors)?;

    Some(ActionDef::new(id, schema))
}