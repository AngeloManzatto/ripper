//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

pub mod descriptor;
pub mod catalog;
pub mod order;
pub mod schedule;

pub use descriptor::{
    SystemKey,
    SystemKeyError,
    SystemDescriptor,
};

pub use catalog::{
    SystemCatalog,
    SystemCatalogError,
};

pub use order::{
    topological_order,
    ScheduleOrderError,
};

pub use schedule::SystemSchedule;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[cfg(test)]
mod tests;
