//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::schema::PayloadSchema;

use super::super::table::Named;

//-----------------------------------------------------
// ActionDef
//-----------------------------------------------------

/// A content-defined action and its expected parameter schema.
///
/// Describes an intention without defining its execution,
/// authorization or consequences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionDef {
    id: String,
    schema: PayloadSchema,
}

//-----------------------------------------------------
// ActionDef impl
//-----------------------------------------------------

impl ActionDef {
    /// Creates an action definition with its parameter schema.
    pub fn new(id: String, schema: PayloadSchema) -> Self {
        Self { id, schema }
    }

    /// Returns the schema describing the action's parameters.
    pub fn schema(&self) -> &PayloadSchema {
        &self.schema
    }
}

//-----------------------------------------------------
// Named impl
//-----------------------------------------------------

impl Named for ActionDef {
    fn name(&self) -> &str {
        &self.id
    }
}