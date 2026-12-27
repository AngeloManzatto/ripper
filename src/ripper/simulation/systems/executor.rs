//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::time::SimulationTick;
use crate::ripper::world::world::World;

use super::super::planning::PlanningBatch;
use super::super::schedule::SystemKey;

use super::{
    BoundSystemSchedule,
    ExecutableSystem,
    SystemPlanningContext,
    SystemProposal,
};

//-----------------------------------------------------
// SystemExecutionFailure
//-----------------------------------------------------

/// Describes a failure reported by an executing system.
#[derive(Debug)]
pub struct SystemExecutionFailure<E> {
    pub system: SystemKey,
    pub target_tick: SimulationTick,
    pub error: E,
}

//-----------------------------------------------------
// SystemProposalBatch
//-----------------------------------------------------

/// Contains the proposals produced by a successfully
/// executed planning system schedule.
///
/// Does not represent committed world changes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SystemProposalBatch {
    target_tick: SimulationTick,
    proposals: Vec<SystemProposal>,
}

//-----------------------------------------------------
// SystemProposalBatch impl
//-----------------------------------------------------

impl SystemProposalBatch {
    /// Returns the target simulation tick.
    pub const fn target_tick(&self) -> SimulationTick {
        self.target_tick
    }

    /// Returns system proposals in execution order.
    pub fn proposals(&self) -> &[SystemProposal] {
        &self.proposals
    }

    /// Consumes the batch and returns its parts.
    pub fn into_parts(self) -> (
        SimulationTick,
        Vec<SystemProposal>,
    ) {
        (self.target_tick, self.proposals)
    }
}

//-----------------------------------------------------
// execute_planning_systems
//-----------------------------------------------------

/// Executes bound planning systems in scheduled order.
///
/// Each system receives an independent context and
/// immutable access to preceding system proposals.
///
/// Execution stops at the first failure, discarding
/// the incomplete proposal batch.
///
/// Does not commit world changes.
pub fn execute_planning_systems<P, E, S>(
    schedule: &BoundSystemSchedule<'_, S>,
    world: &World,
    planning: &PlanningBatch<P>,
) -> Result<
    SystemProposalBatch,
    SystemExecutionFailure<E>,
>
where
    S: ?Sized
        + for<'a> ExecutableSystem<
            SystemPlanningContext<'a, P>,
            E,
        >,
{
    let target_tick = planning.target_tick();

    let mut proposals = Vec::with_capacity(
        schedule.len(),
    );

    for (key, system) in schedule.iter() {
        let mut context = SystemPlanningContext::new(
            key,
            world,
            planning,
            &proposals,
        );

        system
            .execute(&mut context)
            .map_err(|error| {
                SystemExecutionFailure {
                    system: key.clone(),
                    target_tick,
                    error,
                }
            })?;

        let proposal = context.finish();

        proposals.push(proposal);
    }

    Ok(SystemProposalBatch {
        target_tick,
        proposals,
    })
}