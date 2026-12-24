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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedPayload {
    schema: Arc<PayloadSchema>,
    payload: Payload,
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
        validate_payload(
            schema.as_ref(),
            &payload,
        )?;

        Ok(Self {
            schema,
            payload,
        })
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