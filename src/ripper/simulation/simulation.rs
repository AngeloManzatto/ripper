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

use std::collections::BTreeSet;

use crate::ripper::actions::{
    ActionOutcome,
    ActionOutcomeStatus,
};

use crate::ripper::world::world::WorldCommitError;

use super::planning::AttemptPlanningError;

use super::conflict::{
    ActionProposal,
    ChangeProposal,
    ConflictEvaluationError,
    ConflictPolicy,
    ProposalBatch,
    ProposalKey,
    ProposalRejection,
    resolve_conflict_policy,
};

use super::policy::SelectionPolicy;

use super::selection::{
    StepSelection,
    StepSelectionError,
};

use super::vocabulary::ActionVocabularyProvider;

use super::resolution::resolve_selection;
use super::preparation::prepare_batch;

use super::native::{
    NativePlanningError,
    plan_native_batch,
};

use super::movement_policy::MovementPolicy;

use super::systems::{
    BoundSystemSchedule,
    ScheduleCompatibilityError,
    ExecutableSystem,
    SystemImplementations,
    SystemPlanningContext,
    SystemExecutionFailure,
    execute_planning_systems,
};

use super::conflict::{
    ProposalBatchTickMismatch,
    combine_proposals,
};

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
// StepCommitError
//-----------------------------------------------------

/// Describes a failure preventing a simulation step
/// from being committed.
#[derive(Debug)]
pub enum StepCommitError<W, S> {
    Batch(StepBatchError),

    TickMismatch {
        expected: SimulationTick,
        actual: SimulationTick,
    },

    UnknownPendingAttempt(ActionAttemptId),

    DuplicateAttempt(ActionAttemptId),

    WritePolicy(ConflictEvaluationError<W>),

    SpatialPolicy(ConflictEvaluationError<S>),

    World(WorldCommitError),
}

//-----------------------------------------------------
// StepExecutionError
//-----------------------------------------------------

/// Describes a failure preventing the execution
/// of a complete simulation step.
///
/// Ordinary action rejections and individual
/// action-processing failures are preserved in
/// the committed step's outcomes.
#[derive(Debug)]
pub enum StepExecutionError<E, W, S> {
    Batch(StepBatchError),

    Selection(StepSelectionError),

    ScheduleCompatibility(ScheduleCompatibilityError),

    SystemExecution(SystemExecutionFailure<E>),

    ProposalTickMismatch(
        ProposalBatchTickMismatch<NativePlanningError>,
    ),

    Commit(StepCommitError<W, S>),
}

//-----------------------------------------------------
// CommittedStep
//-----------------------------------------------------

/// Records a successfully committed simulation step.
///
/// Preserves action outcomes, earlier processing
/// failures, committed proposals and conflict rejections.
#[derive(Debug)]
pub struct CommittedStep<E> {
    pub tick: SimulationTick,

    pub outcomes: Vec<
        Result<
            ActionAttempt<ActionOutcome>,
            ActionAttempt<AttemptPlanningError<E>>,
        >
    >,

    pub committed: Vec<ChangeProposal>,
    pub rejections: Vec<ProposalRejection>,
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

    /// Resolves and commits a candidate proposal batch.
    ///
    /// Processes competing writes before spatial conflicts.
    /// The first policy must remain satisfied when later
    /// policies remove proposals.
    ///
    /// Updates simulation time and consumes processed
    /// attempts only after successful world commitment.
    ///
    /// Unselected attempts remain pending.
    pub fn commit_proposal_batch<E, W, S>(
        &mut self,
        batch: ProposalBatch<E>,
        write_policy: &W,
        spatial_policy: &S,
    ) -> Result<
        CommittedStep<E>,
        StepCommitError<W::Error, S::Error>,
    >
    where
        W: ConflictPolicy + ?Sized,
        S: ConflictPolicy + ?Sized,
    {
        // Validate the target simulation tick.
        let expected_tick = self
            .pending_batch()
            .map_err(StepCommitError::Batch)?
            .target_tick();

        let (target_tick, attempts, proposals) =
            batch.into_parts();

        if target_tick != expected_tick {
            return Err(StepCommitError::TickMismatch {
                expected: expected_tick,
                actual: target_tick,
            });
        }

        // Validate processed attempt identities.
        let pending_ids: BTreeSet<_> = self
            .pending_attempts
            .iter()
            .map(|attempt| attempt.id())
            .collect();

        let mut processed_ids = BTreeSet::new();

        for result in &attempts {
            let id = match result {
                Ok(attempt) => attempt.id(),
                Err(attempt) => attempt.id(),
            };

            if !pending_ids.contains(&id) {
                return Err(
                    StepCommitError::UnknownPendingAttempt(id)
                );
            }

            if !processed_ids.insert(id) {
                return Err(
                    StepCommitError::DuplicateAttempt(id)
                );
            }
        }

        // Resolve competing exclusive writes.
        let write_resolution = resolve_conflict_policy(
            &self.world,
            target_tick,
            proposals,
            write_policy,
        )
        .map_err(StepCommitError::WritePolicy)?;

        let (remaining, mut rejections) =
            write_resolution.into_parts();

        // Resolve spatial conflicts and dependencies.
        let spatial_resolution = resolve_conflict_policy(
            &self.world,
            target_tick,
            remaining,
            spatial_policy,
        )
        .map_err(StepCommitError::SpatialPolicy)?;

        let (committed, spatial_rejections) =
            spatial_resolution.into_parts();

        rejections.extend(spatial_rejections);

        rejections.sort_unstable_by(|a, b| {
            a.key().cmp(b.key())
        });

        // Prepare final action outcomes.
        let outcomes = attempts
            .into_iter()
            .map(|result| {
                result.map(|attempt| {
                    let id = attempt.id();

                    attempt.map(|proposal| {
                        match proposal {
                            ActionProposal::Proposed(action) => {
                                let key =
                                    ProposalKey::ActionAttempt(id);

                                let status = match rejections
                                    .binary_search_by(|rejection| {
                                        rejection.key().cmp(&key)
                                    })
                                {
                                    Ok(index) => {
                                        ActionOutcomeStatus::Rejected(
                                            rejections[index]
                                                .rejection()
                                                .clone(),
                                        )
                                    }

                                    Err(_) => {
                                        ActionOutcomeStatus::Completed
                                    }
                                };

                                ActionOutcome::new(action, status)
                            }

                            ActionProposal::Rejected {
                                action,
                                rejection,
                            } => {
                                ActionOutcome::new(
                                    action,
                                    ActionOutcomeStatus::Rejected(
                                        rejection,
                                    ),
                                )
                            }
                        }
                    })
                })
            })
            .collect();

        // Commit every surviving world change atomically.
        self.world
            .commit_changes(
                committed
                    .iter()
                    .flat_map(|proposal| proposal.changes())
            )
            .map_err(StepCommitError::World)?;

        // Finalize the successful simulation step.
        self.pending_attempts.retain(|attempt| {
            !processed_ids.contains(&attempt.id())
        });

        self.tick = target_tick;

        Ok(CommittedStep {
            tick: target_tick,
            outcomes,
            committed,
            rejections,
        })
    }

}

//-----------------------------------------------------
// Simulation Step
//-----------------------------------------------------

impl Simulation {

    /// Executes a complete simulation step using the
    /// configured policies and native action planner.
    ///
    /// Processes pending attempts, executes scheduled
    /// planning systems, resolves competing proposals
    /// and commits the surviving world changes.
    ///
    /// Recoverable execution failures preserve the
    /// authoritative world, tick and pending attempts.
    pub fn step<V, T, E, W, S>(
        &mut self,
        selection_policy: &dyn SelectionPolicy,
        vocabulary: &V,
        movement_policy: &dyn MovementPolicy,
        implementations: &SystemImplementations<T>,
        write_policy: &W,
        spatial_policy: &S,
    ) -> Result<
        CommittedStep<NativePlanningError>,
        StepExecutionError<E, W::Error, S::Error>,
    >
    where
        V: ActionVocabularyProvider,

        T: ?Sized
            + for<'a> ExecutableSystem<
                SystemPlanningContext<'a, NativePlanningError>,
                E,
            >,

        W: ConflictPolicy + ?Sized,

        S: ConflictPolicy + ?Sized,
    {
        let proposals = {
            // 1. Select pending attempts.
            let batch = self
                .pending_batch()
                .map_err(StepExecutionError::Batch)?;

            let selected = selection_policy.select(
                &self.world,
                &batch,
            );

            let selection = StepSelection::new(
                &batch,
                selected,
            )
            .map_err(StepExecutionError::Selection)?;

            // 2. Resolve actions.
            let resolution = resolve_selection(
                &self.world,
                &selection,
                vocabulary,
            );

            // 3. Prepare actions.
            let preparation = prepare_batch(
                self.world.registry(),
                resolution,
            );

            // 4. Plan native actions.
            let planning = plan_native_batch(
                &self.world,
                preparation,
                movement_policy,
            );

            // 5. Bind and execute scheduled systems.
            let bound = BoundSystemSchedule::new(
                self.system_schedule(),
                implementations,
            )
            .map_err(
                StepExecutionError::ScheduleCompatibility
            )?;

            let systems = execute_planning_systems(
                &bound,
                &self.world,
                &planning,
            )
            .map_err(StepExecutionError::SystemExecution)?;

            // 6. Combine action and system proposals.
            combine_proposals(planning, systems)
                .map_err(
                    StepExecutionError::ProposalTickMismatch
                )?
        };

        // 7. Resolve conflicts and commit the step.
        self.commit_proposal_batch(
            proposals,
            write_policy,
            spatial_policy,
        )
        .map_err(StepExecutionError::Commit)
    }
    
}