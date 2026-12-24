//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use serde::Deserialize;

use std::collections::HashSet;
use std::path::Path;

use crate::ripper::core::error::FileError;
use crate::ripper::core::schema::{PayloadSchema, SchemaField, ValueType};

//-----------------------------------------------------
// ValueTypeRaw
//-----------------------------------------------------

/// Value type declared in an external payload schema.
#[derive(Debug, Clone, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValueTypeRaw {
    Boolean,
    Integer,
    Text,
    EntityId,
    LevelId,
    Position,
    Location,
    List(Box<ValueTypeRaw>),
}

//-----------------------------------------------------
// SchemaFieldRaw
//-----------------------------------------------------

/// Unvalidated field declaration loaded from external content.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchemaFieldRaw {
    pub name: String,

    #[serde(rename = "type")]
    pub value_type: ValueTypeRaw,
}

//-----------------------------------------------------
// ValueTypeRaw conversion
//-----------------------------------------------------

impl From<&ValueTypeRaw> for ValueType {
    fn from(raw: &ValueTypeRaw) -> Self {
        match raw {
            ValueTypeRaw::Boolean => Self::Boolean,
            ValueTypeRaw::Integer => Self::Integer,
            ValueTypeRaw::Text => Self::Text,
            ValueTypeRaw::EntityId => Self::EntityId,
            ValueTypeRaw::LevelId => Self::LevelId,
            ValueTypeRaw::Position => Self::Position,
            ValueTypeRaw::Location => Self::Location,

            ValueTypeRaw::List(element) => {
                Self::list(Self::from(element.as_ref()))
            }
        }
    }
}

impl From<ValueTypeRaw> for ValueType {
    fn from(raw: ValueTypeRaw) -> Self {
        Self::from(&raw)
    }
}

//-----------------------------------------------------
// Validate Payload Schema
//-----------------------------------------------------

/// Validates external field declarations and constructs a
/// payload schema when no new validation errors are found.
pub fn validate_payload_schema(
    fields: &[SchemaFieldRaw],
    path: &Path,
    errors: &mut Vec<FileError>,
) -> Option<PayloadSchema> {
    let before = errors.len();

    let mut seen = HashSet::new();
    let mut validated = Vec::with_capacity(fields.len());

    for field in fields {
        if !seen.insert(field.name.as_str()) {
            errors.push(FileError::new(
                path.to_path_buf(),
                format!("duplicate schema field: '{}'", field.name),
            ));
        }

        match SchemaField::new(field.name.as_str(), (&field.value_type).into()) {
            Ok(validated_field) => {
                validated.push(validated_field);
            }

            Err(error) => {
                errors.push(FileError::new(
                    path.to_path_buf(),
                    format!("invalid schema field: {error:?}"),
                ));
            }
        }
    }

    if errors.len() > before {
        return None;
    }

    match PayloadSchema::new(validated) {
        Ok(schema) => Some(schema),

        Err(error) => {
            errors.push(FileError::new(
                path.to_path_buf(),
                format!("invalid payload schema: {error:?}"),
            ));

            None
        }
    }
}
