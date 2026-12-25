//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::Registry;
use crate::ripper::content::ids::ActionDefId;

use crate::ripper::payload::{
    Payload,
    PayloadValidationError,
    ValidatedPayload,
};

//-----------------------------------------------------
// DefinedActionError
//-----------------------------------------------------

/// Errors encountered when constructing a
/// data-defined action invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefinedActionError {
    UnknownDefinition {
        def_id: ActionDefId,
    },

    InvalidParameters {
        def_id: ActionDefId,
        errors: Vec<PayloadValidationError>,
    },
}

//-----------------------------------------------------
// DefinedActionFailure
//-----------------------------------------------------

/// A failed action construction containing the original
/// parameters and the reason construction failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinedActionFailure {
    pub parameters: Payload,
    pub error: DefinedActionError,
}

//-----------------------------------------------------
// DefinedAction
//-----------------------------------------------------

/// A data-defined action with validated parameters.
///
/// Guarantees structural compatibility with the action
/// definition, not authorization or successful execution.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DefinedAction {
    def_id: ActionDefId,
    parameters: ValidatedPayload,
}

//-----------------------------------------------------
// DefinedAction impl
//-----------------------------------------------------

impl DefinedAction {
 
    /// Constructs an action invocation using a definition
    /// from the registry.
    pub fn new(
        registry: &Registry,
        def_id: ActionDefId,
        parameters: Payload,
    ) -> Result<Self, DefinedActionError> {
        Self::new_recoverable(
            registry,
            def_id,
            parameters,
        ).map_err(|failure| failure.error)
    }

    /// Constructs an action invocation while preserving
    /// the original parameters if construction fails.
    pub fn new_recoverable(
        registry: &Registry,
        def_id: ActionDefId,
        parameters: Payload,
    ) -> Result<Self, DefinedActionFailure> {
        let Some(def) = registry.try_get(def_id) else {
            return Err(DefinedActionFailure {
                parameters,

                error: DefinedActionError::UnknownDefinition {
                    def_id,
                },
            });
        };

        match ValidatedPayload::new_recoverable(
            def.schema_handle(),
            parameters,
        ) {
            Ok(validated) => Ok(Self {
                def_id,
                parameters: validated,
            }),

            Err(failure) => Err(DefinedActionFailure {
                parameters: failure.payload,

                error: DefinedActionError::InvalidParameters {
                    def_id,
                    errors: failure.errors,
                },
            }),
        }
    }

    /// Returns the semantic action definition identifier.
    pub const fn def_id(&self) -> ActionDefId {
        self.def_id
    }

    /// Returns the action's immutable runtime parameters.
    pub fn parameters(&self) -> &Payload {
        self.parameters.payload()
    }

    /// Returns the parameters with their validated schema.
    pub fn validated_parameters(
        &self,
    ) -> &ValidatedPayload {
        &self.parameters
    }
}