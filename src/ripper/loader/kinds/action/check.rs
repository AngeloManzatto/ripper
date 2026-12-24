//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use super::raw::ActionRaw;

use crate::ripper::core::error::FileError;
use crate::ripper::core::schema::PayloadSchema;
use crate::ripper::loader::schema::validate_payload_schema;
use crate::ripper::packs::check::check_format_version;

//-----------------------------------------------------
// Validate Action
//-----------------------------------------------------

/// Validates an external action definition and returns its
/// validated parameter schema when no new errors are found.
pub fn validate_action(
    raw: &ActionRaw,
    path: &Path,
    errors: &mut Vec<FileError>,
) -> Option<PayloadSchema> {
    let before = errors.len();

    check_format_version(
        raw.format_version,
        path,
        errors,
    );

    let schema = validate_payload_schema(
        &raw.fields,
        path,
        errors,
    );

    if errors.len() > before {
        return None;
    }

    schema
}