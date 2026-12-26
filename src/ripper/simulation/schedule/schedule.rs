//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::{
    SystemCatalog,
    SystemDescriptor,
    SystemKey,
    ScheduleOrderError,
    topological_order,
};

//-----------------------------------------------------
// SystemSchedule
//-----------------------------------------------------

/// Immutable execution schedule of simulation systems.
///
/// Owns a validated system catalog and a precomputed,
/// dependency-compatible execution order.
#[derive(Debug, Default)]
pub struct SystemSchedule {
    catalog: SystemCatalog,
    order: Vec<SystemKey>,
}

//-----------------------------------------------------
// SystemSchedule impl
//-----------------------------------------------------

impl SystemSchedule {
    /// Constructs a system schedule from a catalog.
    ///
    /// Fails if circular dependencies prevent
    /// a valid execution order.
    pub fn new(
        catalog: SystemCatalog,
    ) -> Result<Self, ScheduleOrderError> {
        let order = topological_order(&catalog)?;

        Ok(Self { catalog, order })
    }

    /// Returns the underlying system catalog.
    pub fn catalog(&self) -> &SystemCatalog {
        &self.catalog
    }

    /// Returns the precomputed execution order.
    pub fn order(&self) -> &[SystemKey] {
        &self.order
    }

    /// Returns the number of scheduled systems.
    pub fn len(&self) -> usize {
        self.order.len()
    }

    /// Returns whether the schedule contains no systems.
    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    /// Iterates through system descriptors in
    /// dependency-compatible execution order.
    pub fn iter(
        &self,
    ) -> impl Iterator<Item = &SystemDescriptor> + '_ {
        self.order.iter().map(move |key| {
            self.catalog
                .get(key)
                .expect(
                    "scheduled system must exist in catalog"
                )
        })
    }
}