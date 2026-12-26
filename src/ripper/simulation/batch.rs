//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::{
    ActionAttempt,
    ActionRequest,
};

use crate::ripper::core::time::SimulationTick;

//-----------------------------------------------------
// StepBatchError
//-----------------------------------------------------

/// Describes why a batch for the next simulation step
/// could not be established.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepBatchError {
    TickExhausted,
}

//-----------------------------------------------------
// StepBatch
//-----------------------------------------------------

/// Read-only view of the inputs associated with a
/// proposed simulation step.
///
/// Does not consume requests, advance time or modify
/// the authoritative world state.
#[derive(Debug)]
pub struct StepBatch<'a> {
    target_tick: SimulationTick,
    attempts: &'a [ActionAttempt<ActionRequest>],
}

//-----------------------------------------------------
// StepBatch impl
//-----------------------------------------------------

impl<'a> StepBatch<'a> {
    /// Establishes a batch for the next logical tick.
    pub(super) fn for_next_tick(
        current_tick: SimulationTick,
        attempts: &'a [ActionAttempt<ActionRequest>],
    ) -> Result<Self, StepBatchError> {
        let target_tick = current_tick
            .checked_next()
            .ok_or(StepBatchError::TickExhausted)?;

        Ok(Self {
            target_tick,
            attempts,
        })
    }

    /// Returns the proposed tick for this step.
    pub const fn target_tick(&self) -> SimulationTick {
        self.target_tick
    }

    /// Returns the action attempts associated with
    /// the proposed step.
    pub fn attempts(&self) -> &[ActionAttempt<ActionRequest>] {
        self.attempts
    }

    /// Returns the number of pending attempts.
    pub fn len(&self) -> usize {
        self.attempts.len()
    }

    /// Returns whether the batch contains no attempts.
    pub fn is_empty(&self) -> bool {
        self.attempts.is_empty()
    }
}