//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use serde::Deserialize;

use crate::ripper::loader::schema::SchemaFieldRaw;

//-----------------------------------------------------
// ActionRaw
//-----------------------------------------------------

/// Unvalidated action definition loaded from external content.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionRaw {
    pub format_version: Option<u32>,
    pub description: Option<String>,
    pub fields: Vec<SchemaFieldRaw>,
}