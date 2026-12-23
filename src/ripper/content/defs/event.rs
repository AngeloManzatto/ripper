//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::schema::PayloadSchema;

use super::super::table::Named;

//-----------------------------------------------------
// EventDef
//-----------------------------------------------------

/// Defines a data-driven domain event type.
///
/// Associates a qualified content name with the
/// validated schema of its expected payload.
///
/// Describes an event type rather than an individual
/// event occurrence.
///
/// Does not define when an event occurs, what
/// reactions it triggers or how the world changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventDef {
    id: String,
    schema: PayloadSchema,
}

//-----------------------------------------------------
// EventDef impl
//-----------------------------------------------------

impl EventDef {
    /// Creates an event definition from its qualified
    /// content name and validated payload schema.
    ///
    /// The caller is responsible for supplying a valid
    /// content name, as with other content definitions.
    pub fn new(id: String, schema: PayloadSchema) -> Self {
        Self { id, schema }
    }

    /// Returns the event's expected payload schema.
    pub fn schema(&self) -> &PayloadSchema {
        &self.schema
    }
}

//-----------------------------------------------------
// EventDef Named
//-----------------------------------------------------

impl Named for EventDef {
    fn name(&self) -> &str {
        &self.id
    }
}
