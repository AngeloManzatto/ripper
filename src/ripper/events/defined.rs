//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::Registry;
use crate::ripper::content::ids::EventDefId;

use crate::ripper::payload::{
    Payload,
    PayloadValidationError,
    ValidatedPayload,
};

//-----------------------------------------------------
// DefinedEventError
//-----------------------------------------------------

/// Errors encountered when constructing a data-defined event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefinedEventError {
    UnknownDefinition {
        def_id: EventDefId,
    },

    InvalidPayload {
        def_id: EventDefId,
        errors: Vec<PayloadValidationError>,
    },
}

//-----------------------------------------------------
// DefinedEvent
//-----------------------------------------------------

/// A runtime event associated with a content definition.
///
/// Its payload is guaranteed to satisfy the schema of
/// the selected event definition at construction time.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DefinedEvent {
    def_id: EventDefId,
    payload: ValidatedPayload,
}

//-----------------------------------------------------
// DefinedEvent impl
//-----------------------------------------------------

impl DefinedEvent {
    /// Constructs an event using a definition from the registry.
    pub fn new(
        registry: &Registry,
        def_id: EventDefId,
        payload: Payload,
    ) -> Result<Self, DefinedEventError> {
        let def = registry
            .try_get(def_id)
            .ok_or(
                DefinedEventError::UnknownDefinition {
                    def_id,
                }
            )?;

        let validated = ValidatedPayload::new(
            def.schema_handle(),
            payload,
        ).map_err(|errors| {
            DefinedEventError::InvalidPayload {
                def_id,
                errors,
            }
        })?;

        Ok(Self {
            def_id,
            payload: validated,
        })
    }

    /// Returns the semantic event definition identifier.
    pub const fn def_id(&self) -> EventDefId {
        self.def_id
    }

    /// Returns the event's immutable runtime data.
    pub fn payload(&self) -> &Payload {
        self.payload.payload()
    }

    /// Returns the payload together with its validated schema.
    pub fn validated_payload(&self) -> &ValidatedPayload {
        &self.payload
    }
}