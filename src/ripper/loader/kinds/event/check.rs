//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use super::raw::EventRaw;

use crate::ripper::core::error::FileError;
use crate::ripper::core::schema::PayloadSchema;
use crate::ripper::loader::schema::validate_payload_schema;
use crate::ripper::packs::check::check_format_version;

//-----------------------------------------------------
// Validate Event
//-----------------------------------------------------

/// Validates an external event definition and returns its
/// validated payload schema when no new errors are found.
pub fn validate_event(
    raw: &EventRaw,
    path: &Path,
    errors: &mut Vec<FileError>,
) -> Option<PayloadSchema> {
    let before = errors.len();

    check_format_version(raw.format_version, path, errors);

    let schema = validate_payload_schema(&raw.fields, path, errors);

    if errors.len() > before {
        return None;
    }

    schema
}
