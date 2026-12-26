//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashSet;

use crate::ripper::actions::{
    ActionAttempt,
    ActionAttemptId,
    ActionRequest,
};

use crate::ripper::core::time::SimulationTick;

use super::batch::StepBatch;

//-----------------------------------------------------
// StepSelectionError
//-----------------------------------------------------

/// Describes an invalid selection of action attempts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepSelectionError {
    UnknownAttempt {
        id: ActionAttemptId,
    },
    DuplicateAttempt {
        id: ActionAttemptId,
    },
}

//-----------------------------------------------------
// StepSelection
//-----------------------------------------------------

/// Partitions the pending batch into selected and
/// deferred action attempts.
///
/// Preserves submission order within each collection
/// without establishing execution priority.
#[derive(Debug)]
pub struct StepSelection<'a> {
    target_tick: SimulationTick,
    selected: Vec<&'a ActionAttempt<ActionRequest>>,
    deferred: Vec<&'a ActionAttempt<ActionRequest>>,
}

//-----------------------------------------------------
// StepSelection impl
//-----------------------------------------------------

impl<'a> StepSelection<'a> {
    /// Creates a selection from the proposed step batch.
    ///
    /// Every selected identity must belong to the batch
    /// and must appear only once.
    pub fn new(
        batch: &'a StepBatch<'_>,
        selected_ids: impl IntoIterator<Item = ActionAttemptId>,
    ) -> Result<Self, StepSelectionError> {
        let available: HashSet<_> = batch
            .attempts()
            .iter()
            .map(|attempt| attempt.id())
            .collect();

        let mut requested = HashSet::new();

        for id in selected_ids {
            if !available.contains(&id) {
                return Err(
                    StepSelectionError::UnknownAttempt { id }
                );
            }

            if !requested.insert(id) {
                return Err(
                    StepSelectionError::DuplicateAttempt { id }
                );
            }
        }

        let (selected, deferred): (Vec<_>, Vec<_>) = batch
            .attempts()
            .iter()
            .partition(|attempt| {
                requested.contains(&attempt.id())
            });

        Ok(Self {
            target_tick: batch.target_tick(),
            selected,
            deferred,
        })
    }

    /// Returns the proposed simulation tick.
    pub const fn target_tick(&self) -> SimulationTick {
        self.target_tick
    }

    /// Returns the attempts selected for processing.
    pub fn selected(&self) -> &[&ActionAttempt<ActionRequest>] {
        &self.selected
    }

    /// Returns the attempts deferred from this step.
    pub fn deferred(&self) -> &[&ActionAttempt<ActionRequest>] {
        &self.deferred
    }
}