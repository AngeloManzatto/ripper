//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::ActionAttemptId;
use crate::ripper::world::world::World;

use super::batch::StepBatch;

//-----------------------------------------------------
// SelectionPolicy
//-----------------------------------------------------

/// Determines which pending action attempts should
/// participate in a proposed simulation step.
///
/// Implementations inspect the world and pending batch
/// without modifying the authoritative world state.
pub trait SelectionPolicy {
    fn select(
        &self,
        world: &World,
        batch: &StepBatch<'_>,
    ) -> Vec<ActionAttemptId>;
}

//-----------------------------------------------------
// SelectAll
//-----------------------------------------------------

/// Selects every action attempt in the pending batch.
///
/// Does not establish execution priority or resolve
/// conflicts between attempts.
#[derive(Debug, Default, Clone, Copy)]
pub struct SelectAll;

//-----------------------------------------------------
// SelectAll impl
//-----------------------------------------------------

impl SelectionPolicy for SelectAll {
    fn select(
        &self,
        _world: &World,
        batch: &StepBatch<'_>,
    ) -> Vec<ActionAttemptId> {
        batch
            .attempts()
            .iter()
            .map(|attempt| attempt.id())
            .collect()
    }
}