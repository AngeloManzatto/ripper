//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::actions::ActionVocabulary;

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::core::time::SimulationTick;
use crate::ripper::world::world::World;

use super::super::{
    BoundSystemSchedule,
    ExecutableSystem,
    SystemImplementations,
    SystemPlanningContext,
    execute_planning_systems,
};

use super::super::super::Simulation;

use super::super::super::schedule::{
    SystemCatalog,
    SystemDescriptor,
    SystemKey,
    SystemSchedule,
};

use super::super::super::selection::StepSelection;
use super::super::super::resolution::resolve_selection;
use super::super::super::preparation::prepare_batch;

use super::super::super::planning::{
    plan_batch,
    PlanningBatch,
};

use super::super::super::plan::ActionPlanDecision;

//-----------------------------------------------------
// Test error
//-----------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
enum TestError {
    UnexpectedPreviousProposals,
    Failed,
}

//-----------------------------------------------------
// CheckPrevious
//-----------------------------------------------------

struct CheckPrevious(usize);

impl<'a> ExecutableSystem<
    SystemPlanningContext<'a, ()>,
    TestError,
> for CheckPrevious {
    fn execute(
        &self,
        context: &mut SystemPlanningContext<'a, ()>,
    ) -> Result<(), TestError> {
        if context.previous_proposals().len() == self.0 {
            Ok(())
        } else {
            Err(TestError::UnexpectedPreviousProposals)
        }
    }
}

//-----------------------------------------------------
// FailingSystem
//-----------------------------------------------------

struct FailingSystem;

impl<'a> ExecutableSystem<
    SystemPlanningContext<'a, ()>,
    TestError,
> for FailingSystem {
    fn execute(
        &self,
        context: &mut SystemPlanningContext<'a, ()>,
    ) -> Result<(), TestError> {
        if context.previous_proposals().len() != 1 {
            return Err(TestError::UnexpectedPreviousProposals);
        }

        Err(TestError::Failed)
    }
}

//-----------------------------------------------------
// MustNotRun
//-----------------------------------------------------

struct MustNotRun;

impl<'a> ExecutableSystem<
    SystemPlanningContext<'a, ()>,
    TestError,
> for MustNotRun {
    fn execute(
        &self,
        _context: &mut SystemPlanningContext<'a, ()>,
    ) -> Result<(), TestError> {
        panic!("system executed after an earlier failure");
    }
}

//-----------------------------------------------------
// Test implementations
//-----------------------------------------------------

type TestSystems = SystemImplementations<
    dyn for<'a> ExecutableSystem<
        SystemPlanningContext<'a, ()>,
        TestError,
    >,
>;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn test_simulation() -> (
    Simulation,
    PlanningBatch<()>,
) {
    let registry = Arc::new(
        Registry::new(RegistryDefs::default()),
    );

    let simulation = Simulation::new(
        World::new(registry),
    );

    let batch = simulation.pending_batch().unwrap();

    let selection = StepSelection::new(
        &batch,
        [],
    )
    .unwrap();

    let vocabulary = ActionVocabulary::new([]).unwrap();

    let resolution = resolve_selection(
        simulation.world(),
        &selection,
        &vocabulary,
    );

    let preparation = prepare_batch(
        simulation.world().registry(),
        resolution,
    );

    let planning = plan_batch(
        preparation,
        |_| {
            Ok::<_, ()>(
                ActionPlanDecision::Proposed(vec![]),
            )
        },
    );

    (simulation, planning)
}

fn create_schedule(
    descriptors: impl IntoIterator<Item = SystemDescriptor>,
) -> SystemSchedule {
    let catalog = SystemCatalog::new(
        descriptors,
    )
    .unwrap();

    SystemSchedule::new(catalog).unwrap()
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn executor_runs_systems_in_scheduled_order() {
    let (simulation, planning) = test_simulation();

    let first = SystemKey::new("test:z_first").unwrap();

    let second = SystemKey::new("test:a_second").unwrap();

    let schedule = create_schedule([
        SystemDescriptor::new(
            second.clone(),
            [first.clone()],
        ),

        SystemDescriptor::new(
            first.clone(),
            [],
        ),
    ]);

    let mut systems = TestSystems::new();

    systems
        .register(
            second.clone(),
            Box::new(CheckPrevious(1)),
        )
        .unwrap();

    systems
        .register(
            first.clone(),
            Box::new(CheckPrevious(0)),
        )
        .unwrap();

    let bound = BoundSystemSchedule::new(
        &schedule,
        &systems,
    )
    .unwrap();

    let batch = execute_planning_systems(
        &bound,
        simulation.world(),
        &planning,
    )
    .unwrap();

    assert_eq!(
        batch.target_tick(),
        SimulationTick::new(1),
    );

    assert_eq!(batch.proposals().len(), 2);

    assert_eq!(
        batch.proposals()[0].source(),
        &first,
    );

    assert_eq!(
        batch.proposals()[1].source(),
        &second,
    );

    assert_eq!(simulation.tick(), SimulationTick::ZERO);
    assert!(simulation.event_log().is_empty());
}

#[test]
fn executor_stops_after_system_failure() {
    let (simulation, planning) = test_simulation();

    let first = SystemKey::new("test:first").unwrap();

    let failing = SystemKey::new("test:failing").unwrap();

    let last = SystemKey::new("test:last").unwrap();

    let schedule = create_schedule([
        SystemDescriptor::new(first.clone(), []),

        SystemDescriptor::new(
            failing.clone(),
            [first.clone()],
        ),

        SystemDescriptor::new(
            last.clone(),
            [failing.clone()],
        ),
    ]);

    let mut systems = TestSystems::new();

    systems
        .register(
            first,
            Box::new(CheckPrevious(0)),
        )
        .unwrap();

    systems
        .register(
            failing.clone(),
            Box::new(FailingSystem),
        )
        .unwrap();

    systems
        .register(
            last,
            Box::new(MustNotRun),
        )
        .unwrap();

    let bound = BoundSystemSchedule::new(
        &schedule,
        &systems,
    )
    .unwrap();

    let failure = execute_planning_systems(
        &bound,
        simulation.world(),
        &planning,
    )
    .unwrap_err();

    assert_eq!(failure.system, failing);
    assert_eq!(failure.error, TestError::Failed);

    assert_eq!(
        failure.target_tick,
        SimulationTick::new(1),
    );

    assert_eq!(simulation.tick(), SimulationTick::ZERO);
    assert!(simulation.event_log().is_empty());
}

#[test]
fn executor_supports_empty_schedule() {
    let (simulation, planning) = test_simulation();

    let schedule = SystemSchedule::default();

    let systems = TestSystems::new();

    let bound = BoundSystemSchedule::new(
        &schedule,
        &systems,
    )
    .unwrap();

    let batch = execute_planning_systems(
        &bound,
        simulation.world(),
        &planning,
    )
    .unwrap();

    assert!(batch.proposals().is_empty());

    assert_eq!(
        batch.target_tick(),
        SimulationTick::new(1),
    );

    assert_eq!(simulation.tick(), SimulationTick::ZERO);
}