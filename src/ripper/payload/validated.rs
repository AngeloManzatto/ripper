//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::core::schema::PayloadSchema;

use super::data::Payload;

use super::validation::{
    validate_payload,
    PayloadValidationError,
};

//-----------------------------------------------------
// ValidatedPayload
//-----------------------------------------------------

/// An immutable payload successfully validated against
/// a shared schema.
///
/// Guarantees structural compatibility with its schema,
/// but does not guarantee gameplay validity.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ValidatedPayload {
    schema: Arc<PayloadSchema>,
    payload: Payload,
}

//-----------------------------------------------------
// PayloadValidationFailure
//-----------------------------------------------------

/// A failed validation containing the original payload
/// and the associated diagnostic errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayloadValidationFailure {
    pub payload: Payload,
    pub errors: Vec<PayloadValidationError>,
}

//-----------------------------------------------------
// ValidatedPayload impl
//-----------------------------------------------------

impl ValidatedPayload {
    /// Constructs a payload only if it satisfies the schema.
    pub fn new(
        schema: Arc<PayloadSchema>,
        payload: Payload,
    ) -> Result<Self, Vec<PayloadValidationError>> {
        Self::new_recoverable(schema, payload)
            .map_err(|failure| failure.errors)
    }

    /// Validates a payload while preserving the original
    /// data in the event of failure.
    pub fn new_recoverable(
        schema: Arc<PayloadSchema>,
        payload: Payload,
    ) -> Result<Self, PayloadValidationFailure> {
        match validate_payload(schema.as_ref(), &payload) {
            Ok(()) => Ok(Self {
                schema,
                payload,
            }),

            Err(errors) => Err(PayloadValidationFailure {
                payload,
                errors,
            }),
        }
    }

    /// Returns the schema used to validate the payload.
    pub fn schema(&self) -> &PayloadSchema {
        self.schema.as_ref()
    }

    /// Returns the validated payload data.
    pub fn payload(&self) -> &Payload {
        &self.payload
    }

    /// Returns whether this payload was validated against
    /// a structurally equivalent schema.
    pub fn matches_schema(
        &self,
        schema: &PayloadSchema,
    ) -> bool {
        self.schema() == schema
    }
}