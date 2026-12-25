//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

pub mod data;
pub mod list;
pub mod validation;
pub mod validated;
pub mod value;

pub use data::{Payload, PayloadError};
pub use list::{RuntimeList, RuntimeListError};
pub use value::RuntimeValue;
pub use validation::{
    validate_payload,
    PayloadValidationError,
};
pub use validated::{
    ValidatedPayload,
    PayloadValidationFailure,
};

#[cfg(test)]
pub mod tests;
