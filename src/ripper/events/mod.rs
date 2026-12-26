//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

pub mod ids;
pub mod domain;
pub mod defined;
pub mod stamp;
pub mod envelope;
pub mod causality;
pub mod log;

pub use domain::{
    DomainEvent,
    EntityRelocated,
    NativeEvent,
};

pub use defined::{
    DefinedEvent,
    DefinedEventError,
};

pub use stamp::EventStamp;

pub use ids::{
    EventId,
    EventIdAllocator,
};

pub use envelope::{
    EventMetadata,
    EventEnvelope,
};

pub use causality::EventCause;

pub use log::{
    EventLog,
    EventRecordError,
    EventRecordFailure,
};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[cfg(test)]
mod tests;
