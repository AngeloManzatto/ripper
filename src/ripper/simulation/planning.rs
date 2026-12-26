//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::{
    ActionAttempt,
    PreparedAction,
};

use crate::ripper::core::time::SimulationTick;

use super::plan::{
    ActionPlan,
    ActionPlanDecision,
};

use super::preparation::{
    AttemptPreparationError,
    PreparationBatch,
};

//-----------------------------------------------------
// AttemptPlanningError
//-----------------------------------------------------

/// Represents a failure encountered before or during
/// action planning.
///
/// Gameplay rejection is represented by ActionPlan,
/// not by this error type.
#[derive(Debug)]
pub enum AttemptPlanningError<E> {
    Preparation(AttemptPreparationError),

    Planning {
        action: PreparedAction,
        error: E,
    },
}

//-----------------------------------------------------
// AttemptPlanningResult
//-----------------------------------------------------

/// The planning result associated with an action attempt.
pub type AttemptPlanningResult<E> = Result<
    ActionAttempt<ActionPlan>,
    ActionAttempt<AttemptPlanningError<E>>,
>;

//-----------------------------------------------------
// PlanningBatch
//-----------------------------------------------------

/// Contains the planning results for the action attempts
/// selected for a simulation tick.
#[derive(Debug)]
pub struct PlanningBatch<E> {
    target_tick: SimulationTick,
    results: Vec<AttemptPlanningResult<E>>,
}

//-----------------------------------------------------
// PlanningBatch impl
//-----------------------------------------------------

impl<E> PlanningBatch<E> {
    /// Returns the target simulation tick.
    pub const fn target_tick(&self) -> SimulationTick {
        self.target_tick
    }

    /// Returns the planning results.
    pub fn results(&self) -> &[AttemptPlanningResult<E>] {
        &self.results
    }

    /// Consumes the batch and returns its constituent parts.
    pub fn into_parts(self) -> (
        SimulationTick,
        Vec<AttemptPlanningResult<E>>,
    ) {
        (self.target_tick, self.results)
    }
}

//-----------------------------------------------------
// plan_batch
//-----------------------------------------------------

/// Transforms prepared action attempts into action plans.
///
/// Earlier failures are preserved. Successfully prepared
/// actions are evaluated by the supplied planner.
///
/// This function does not commit world changes.
pub fn plan_batch<E>(
    preparation: PreparationBatch,
    mut planner: impl FnMut(
        &PreparedAction,
    ) -> Result<ActionPlanDecision, E>,
) -> PlanningBatch<E> {
    let (target_tick, attempts) = preparation.into_parts();

    let results = attempts
        .into_iter()
        .map(|result| {
            match result {
                Ok(attempt) => {
                    attempt.try_map(|action| {
                        match planner(&action) {
                            Ok(decision) => {
                                Ok(ActionPlan::new(
                                    action,
                                    decision,
                                ))
                            }

                            Err(error) => {
                                Err(
                                    AttemptPlanningError::Planning {
                                        action,
                                        error,
                                    },
                                )
                            }
                        }
                    })
                }

                Err(attempt) => {
                    Err(
                        attempt.map(
                            AttemptPlanningError::Preparation,
                        ),
                    )
                }
            }
        })
        .collect();

    PlanningBatch {
        target_tick,
        results,
    }
}