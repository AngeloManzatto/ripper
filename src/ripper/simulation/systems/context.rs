//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::time::SimulationTick;

use crate::ripper::world::change::WorldChange;
use crate::ripper::world::world::World;

use super::super::planning::PlanningBatch;
use super::super::schedule::SystemKey;

//-----------------------------------------------------
// SystemProposal
//-----------------------------------------------------

/// Contains candidate world changes produced by a
/// simulation system.
///
/// These changes have not yet been authorized or committed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SystemProposal {
    source: SystemKey,
    changes: Vec<WorldChange>,
}

//-----------------------------------------------------
// SystemProposal impl
//-----------------------------------------------------

impl SystemProposal {
    /// Returns the identity of the proposing system.
    pub fn source(&self) -> &SystemKey {
        &self.source
    }

    /// Returns the proposed world changes.
    pub fn changes(&self) -> &[WorldChange] {
        &self.changes
    }

    /// Consumes the proposal and returns its parts.
    pub fn into_parts(self) -> (
        SystemKey,
        Vec<WorldChange>,
    ) {
        (self.source, self.changes)
    }
}

//-----------------------------------------------------
// SystemPlanningContext
//-----------------------------------------------------

/// Provides controlled access to simulation information
/// during the execution of a planning system.
///
/// World state, existing action plans and previous
/// system proposals are accessible but immutable.
///
/// Newly proposed changes remain local to this context.
pub struct SystemPlanningContext<'a, E> {
    source: &'a SystemKey,
    world: &'a World,
    planning: &'a PlanningBatch<E>,
    previous: &'a [SystemProposal],
    changes: Vec<WorldChange>,
}

//-----------------------------------------------------
// SystemPlanningContext impl
//-----------------------------------------------------

impl<'a, E> SystemPlanningContext<'a, E> {
    /// Creates a planning context for a single system.
    pub(super) fn new(
        source: &'a SystemKey,
        world: &'a World,
        planning: &'a PlanningBatch<E>,
        previous: &'a [SystemProposal],
    ) -> Self {
        Self {
            source,
            world,
            planning,
            previous,
            changes: Vec::new(),
        }
    }

    /// Returns the identity of the executing system.
    pub fn source(&self) -> &SystemKey {
        self.source
    }

    /// Returns the target simulation tick.
    pub fn target_tick(&self) -> SimulationTick {
        self.planning.target_tick()
    }

    /// Returns immutable access to the current world.
    pub fn world(&self) -> &World {
        self.world
    }

    /// Returns the existing action planning batch.
    pub fn planning(&self) -> &PlanningBatch<E> {
        self.planning
    }

    /// Returns proposals produced by preceding systems.
    pub fn previous_proposals(&self) -> &[SystemProposal] {
        self.previous
    }

    /// Adds a candidate world change to this context.
    pub fn propose_change(
        &mut self,
        change: WorldChange,
    ) {
        self.changes.push(change);
    }

    /// Returns changes proposed by the current system.
    pub fn proposed_changes(&self) -> &[WorldChange] {
        &self.changes
    }

    /// Consumes the context and produces its proposal.
    ///
    /// Does not commit changes to the world.
    pub(super) fn finish(self) -> SystemProposal {
        SystemProposal {
            source: self.source.clone(),
            changes: self.changes,
        }
    }
}