//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::schedule::{
    SystemKey,
    SystemSchedule,
};

use super::SystemImplementations;

//-----------------------------------------------------
// ScheduleCompatibilityError
//-----------------------------------------------------

/// Indicates that required executable implementations
/// are missing from a system schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleCompatibilityError {
    MissingImplementations {
        keys: Vec<SystemKey>,
    },
}

//-----------------------------------------------------
// BoundSystemSchedule
//-----------------------------------------------------

/// A validated association between scheduled system
/// identities and their executable implementations.
///
/// Preserves the dependency-compatible execution order
/// established by SystemSchedule.
pub struct BoundSystemSchedule<'a, S: ?Sized> {
    systems: Vec<(&'a SystemKey, &'a S)>,
}

//-----------------------------------------------------
// BoundSystemSchedule impl
//-----------------------------------------------------

impl<'a, S: ?Sized> BoundSystemSchedule<'a, S> {
    /// Binds each scheduled system to its implementation.
    ///
    /// Returns all missing implementation keys when
    /// compatibility validation fails.
    pub fn new(
        schedule: &'a SystemSchedule,
        implementations: &'a SystemImplementations<S>,
    ) -> Result<Self, ScheduleCompatibilityError> {
        let mut systems = Vec::with_capacity(
            schedule.len(),
        );

        let mut missing = Vec::new();

        for key in schedule.order() {
            match implementations.get(key) {
                Some(implementation) => {
                    systems.push((key, implementation));
                }

                None => {
                    missing.push(key.clone());
                }
            }
        }

        if !missing.is_empty() {
            return Err(
                ScheduleCompatibilityError::MissingImplementations {
                    keys: missing,
                },
            );
        }

        Ok(Self { systems })
    }

    /// Returns the number of bound systems.
    pub fn len(&self) -> usize {
        self.systems.len()
    }

    /// Returns whether the bound schedule is empty.
    pub fn is_empty(&self) -> bool {
        self.systems.is_empty()
    }

    /// Iterates through systems in scheduled execution order.
    pub fn iter(
        &self,
    ) -> impl Iterator<Item = (&'a SystemKey, &'a S)> + '_ {
        self.systems.iter().copied()
    }
}