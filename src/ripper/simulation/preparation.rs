//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::{
    ActionAttempt,
    ActionPreparationFailure,
    PreparedAction,
    prepare_action,
};

use crate::ripper::content::Registry;
use crate::ripper::core::time::SimulationTick;

use super::{
    AttemptResolutionError,
    ResolutionBatch,
};

//-----------------------------------------------------
// AttemptPreparationError
//-----------------------------------------------------

/// Preserves failures encountered during resolution
/// or preparation of an individual action attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttemptPreparationError {
    Resolution(AttemptResolutionError),
    Preparation(ActionPreparationFailure),
}

//-----------------------------------------------------
// AttemptPreparationResult
//-----------------------------------------------------

/// Represents a prepared action attempt or a failure
/// encountered during its processing.
pub type AttemptPreparationResult = Result<
    ActionAttempt<PreparedAction>,
    ActionAttempt<AttemptPreparationError>,
>;

//-----------------------------------------------------
// PreparationBatch
//-----------------------------------------------------

/// Results of preparing the resolved action attempts
/// associated with a proposed simulation step.
#[derive(Debug)]
pub struct PreparationBatch {
    target_tick: SimulationTick,
    results: Vec<AttemptPreparationResult>,
}

//-----------------------------------------------------
// PreparationBatch impl
//-----------------------------------------------------

impl PreparationBatch {
    /// Returns the proposed simulation tick.
    pub const fn target_tick(&self) -> SimulationTick {
        self.target_tick
    }

    /// Returns the individual preparation results.
    pub fn results(&self) -> &[AttemptPreparationResult] {
        &self.results
    }

    /// Consumes the batch and returns its owned parts.
    pub fn into_parts(self) -> (
        SimulationTick,
        Vec<AttemptPreparationResult>,
    ) {
        (self.target_tick, self.results)
    }
}

//-----------------------------------------------------
// Prepare Batch
//-----------------------------------------------------

/// Prepares successfully resolved actions while
/// preserving previous resolution failures.
///
/// Does not modify the authoritative simulation state.
pub fn prepare_batch(
    registry: &Registry,
    resolution: ResolutionBatch,
) -> PreparationBatch {
    let (target_tick, results) = resolution.into_parts();

    let results = results
        .into_iter()
        .map(|result| {
            match result {
                Ok(attempt) => {
                    attempt.try_map(|resolved| {
                        prepare_action(registry, resolved)
                            .map_err(
                                AttemptPreparationError::Preparation
                            )
                    })
                }

                Err(failure) => {
                    Err(
                        failure.map(
                            AttemptPreparationError::Resolution
                        )
                    )
                }
            }
        })
        .collect();

    PreparationBatch {
        target_tick,
        results,
    }
}