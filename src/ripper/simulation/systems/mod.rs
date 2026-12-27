//-----------------------------------------------------
// Modules
//-----------------------------------------------------

mod executable;
mod implementations;
mod compatibility;
mod context;
mod executor;

//-----------------------------------------------------
// Public API
//-----------------------------------------------------

pub use executable::ExecutableSystem;

pub use implementations::{
    DuplicateSystemImplementation,
    SystemImplementations,
};

pub use compatibility::{
    BoundSystemSchedule,
    ScheduleCompatibilityError,
};

pub use context::{
    SystemPlanningContext,
    SystemProposal,
};

pub use executor::{
    execute_planning_systems,
    SystemExecutionFailure,
    SystemProposalBatch,
};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[cfg(test)]
mod tests;