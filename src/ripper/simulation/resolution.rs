//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::{
    ActionAttempt,
    ActionRequest,
    ActionResolutionError,
    ResolvedAction,
    resolve_action,
};

use crate::ripper::core::time::SimulationTick;
use crate::ripper::world::world::World;

use super::{
    ActionVocabularyProvider,
    StepSelection,
};

//-----------------------------------------------------
// AttemptResolutionError
//-----------------------------------------------------

/// Describes why an individual selected action attempt
/// could not be resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttemptResolutionError {
    MissingVocabulary {
        request: ActionRequest,
    },

    Resolution(ActionResolutionError),
}

//-----------------------------------------------------
// AttemptResolutionResult
//-----------------------------------------------------

/// Preserves the attempt identity regardless of
/// whether resolution succeeds or fails.
pub type AttemptResolutionResult = Result<
    ActionAttempt<ResolvedAction>,
    ActionAttempt<AttemptResolutionError>,
>;

//-----------------------------------------------------
// ResolutionBatch
//-----------------------------------------------------

/// Results of resolving the selected action attempts
/// for a proposed simulation step.
///
/// Preserves selection order and individual failures.
#[derive(Debug)]
pub struct ResolutionBatch {
    target_tick: SimulationTick,
    results: Vec<AttemptResolutionResult>,
}

//-----------------------------------------------------
// ResolutionBatch impl
//-----------------------------------------------------

impl ResolutionBatch {
    /// Returns the proposed simulation tick.
    pub const fn target_tick(&self) -> SimulationTick {
        self.target_tick
    }

    /// Returns the individual resolution results.
    pub fn results(&self) -> &[AttemptResolutionResult] {
        &self.results
    }

    /// Consumes the batch and returns its owned parts.
    pub fn into_parts(self) -> (
        SimulationTick,
        Vec<AttemptResolutionResult>,
    ) {
        (self.target_tick, self.results)
    }
}

//-----------------------------------------------------
// Resolve Selection
//-----------------------------------------------------

/// Resolves selected action attempts using their
/// contextual vocabularies.
///
/// The original pending requests remain unchanged.
/// The supplied world must correspond to the selection.
pub fn resolve_selection(
    world: &World,
    selection: &StepSelection<'_>,
    provider: &dyn ActionVocabularyProvider,
) -> ResolutionBatch {
    let results = selection
        .selected()
        .iter()
        .map(|attempt| {
            let attempt = (**attempt).clone();

            attempt.try_map(|request| {
                let Some(vocabulary) = provider.vocabulary_for(
                    world,
                    request.actor(),
                ) else {
                    return Err(
                        AttemptResolutionError::MissingVocabulary {
                            request,
                        }
                    );
                };

                resolve_action(vocabulary, request)
                    .map_err(AttemptResolutionError::Resolution)
            })
        })
        .collect();

    ResolutionBatch {
        target_tick: selection.target_tick(),
        results,
    }
}