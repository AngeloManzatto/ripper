//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::core::time::SimulationTick;
use crate::ripper::world::world::World;

use crate::ripper::core::namespace::{
    AuthorityId,
    NamespaceAuthority,
};

use crate::ripper::events::EventLog;

use crate::ripper::actions::{
    ActionAttempt,
    ActionAttemptId,
    ActionAttemptIdAllocator,
    ActionRequest,
};

use super::batch::{
    StepBatch,
    StepBatchError,
};

use super::schedule::SystemSchedule;

//-----------------------------------------------------
// Simulation
//-----------------------------------------------------

/// Owns the authoritative state, logical time and
/// event history of a running simulation.
///
/// Independent of controllers, rendering and
/// wall-clock time.
pub struct Simulation {
    world: World,
    tick: SimulationTick,
    authority: NamespaceAuthority,
    event_log: EventLog,
    attempt_allocator: ActionAttemptIdAllocator,
    pending_attempts: Vec<ActionAttempt<ActionRequest>>,
    system_schedule: Arc<SystemSchedule>,
}

//-----------------------------------------------------
// ActionSubmissionError
//-----------------------------------------------------

/// Describes why the simulation could not register
/// an action attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionSubmissionError {
    IdentityExhausted {
        request: ActionRequest,
    },
}

//-----------------------------------------------------
// Simulation impl
//-----------------------------------------------------

impl Simulation {
    
    /// Creates a simulation with an empty system schedule.
    pub fn new(world: World) -> Self {
        Self::with_schedule(
            world,
            Arc::new(SystemSchedule::default()),
        )
    }

    /// Creates a simulation with a validated system schedule.
    pub fn with_schedule(
        world: World,
        system_schedule: Arc<SystemSchedule>,
    ) -> Self {
        let mut authority = NamespaceAuthority::new();

        let event_token = authority
            .allocate()
            .expect(
                "fresh simulation authority must allocate event namespace"
            );

        let attempt_token = authority
            .allocate()
            .expect(
                "fresh simulation authority must allocate action attempt namespace"
            );

        Self {
            world,
            tick: SimulationTick::ZERO,
            authority,
            event_log: EventLog::new(event_token),
            attempt_allocator: ActionAttemptIdAllocator::new(
                attempt_token,
            ),
            pending_attempts: Vec::new(),
            system_schedule,
        }
    }

    /// Returns the authoritative world state.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Returns the current committed simulation tick.
    pub const fn tick(&self) -> SimulationTick {
        self.tick
    }

    /// Returns the simulation's runtime authority identity.
    pub fn authority_id(&self) -> AuthorityId {
        self.authority.id()
    }

    /// Returns the recorded simulation event history.
    pub fn event_log(&self) -> &EventLog {
        &self.event_log
    }

    /// Returns the simulation's current system schedule.
    pub fn system_schedule(&self) -> &SystemSchedule {
        self.system_schedule.as_ref()
    }

    /// Registers an action request for future processing.
    ///
    /// Assigns an independent runtime attempt identity.
    /// Does not execute the action or advance simulation time.
    pub fn submit_action(
        &mut self,
        request: ActionRequest,
    ) -> Result<ActionAttemptId, ActionSubmissionError> {
        let Some(id) = self.attempt_allocator.allocate() else {
            return Err(
                ActionSubmissionError::IdentityExhausted {
                    request,
                }
            );
        };

        let attempt = ActionAttempt::new(id, request);

        self.pending_attempts.push(attempt);

        Ok(id)
    }

    /// Returns the action attempts awaiting processing.
    ///
    /// The collection preserves submission order, which
    /// does not necessarily determine execution priority.
    pub fn pending_attempts(&self) -> &[ActionAttempt<ActionRequest>] {
        &self.pending_attempts
    }

    /// Returns a read-only batch for the proposed next
    /// simulation step.
    ///
    /// Does not commit the step or consume pending attempts.
    pub fn pending_batch(&self) -> Result<StepBatch<'_>, StepBatchError> {
        StepBatch::for_next_tick(
            self.tick,
            &self.pending_attempts,
        )
    }

}