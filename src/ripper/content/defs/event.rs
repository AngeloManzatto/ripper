//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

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
    schema: Arc<PayloadSchema>,
}

//-----------------------------------------------------
// EventDef impl
//-----------------------------------------------------

impl EventDef {
    /// Creates an event definition with its payload schema.
    pub fn new(id: String, schema: PayloadSchema) -> Self {
        Self {
            id,
            schema: Arc::new(schema),
        }
    }

    /// Returns the event's payload schema.
    pub fn schema(&self) -> &PayloadSchema {
        self.schema.as_ref()
    }

    /// Returns a shared handle to the event's payload schema.
    pub fn schema_handle(&self) -> Arc<PayloadSchema> {
        Arc::clone(&self.schema)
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
