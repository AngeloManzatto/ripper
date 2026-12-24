//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::schema::{
    PayloadSchema,
    ValueType,
};

use super::data::Payload;

//-----------------------------------------------------
// PayloadValidationError
//-----------------------------------------------------

/// Describes an incompatibility between a runtime
/// payload and its declared schema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayloadValidationError {
    MissingField {
        field: String,
    },

    UnexpectedField {
        field: String,
    },

    TypeMismatch {
        field: String,
        expected: ValueType,
        actual: ValueType,
    },
}

//-----------------------------------------------------
// Validate Payload
//-----------------------------------------------------

/// Validates a payload against its declared schema.
///
/// Collects missing fields and type mismatches in schema
/// order, followed by unexpected fields in payload order.
///
/// Does not inspect or modify simulation state.
pub fn validate_payload(
    schema: &PayloadSchema,
    payload: &Payload,
) -> Result<(), Vec<PayloadValidationError>> {
    let mut errors = Vec::new();

    // Check every declared field.
    for (name, expected) in schema.iter() {
        match payload.get(name) {
            None => {
                errors.push(
                    PayloadValidationError::MissingField {
                        field: name.to_string(),
                    }
                );
            }

            Some(value) => {
                if !value.matches_type(expected) {
                    errors.push(
                        PayloadValidationError::TypeMismatch {
                            field: name.to_string(),
                            expected: expected.clone(),
                            actual: value.value_type(),
                        }
                    );
                }
            }
        }
    }

    // Check for undeclared fields.
    for (name, _) in payload.iter() {
        if schema.field_type(name).is_none() {
            errors.push(
                PayloadValidationError::UnexpectedField {
                    field: name.to_string(),
                }
            );
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}