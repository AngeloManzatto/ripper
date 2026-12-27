//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::actions::{
    ActionBinding,
    ActionCode,
    ActionIntent,
    ActionRejection,
    ActionRequest,
    ActionVocabulary,
};

use crate::ripper::content::{Registry, RegistryDefs};

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::time::SimulationTick;

use crate::ripper::payload::Payload;

use crate::ripper::world::ids::EntityId;
use crate::ripper::world::world::World;

use crate::ripper::simulation::Simulation;
use crate::ripper::simulation::selection::StepSelection;
use crate::ripper::simulation::resolution::resolve_selection;
use crate::ripper::simulation::preparation::prepare_batch;

use crate::ripper::simulation::planning::{
    plan_batch,
    PlanningBatch,
    AttemptPlanningError,
};

use crate::ripper::simulation::plan::ActionPlanDecision;

use crate::ripper::simulation::schedule::{
    SystemCatalog,
    SystemDescriptor,
    SystemKey,
    SystemSchedule,
};

use crate::ripper::simulation::systems::{
    BoundSystemSchedule,
    ExecutableSystem,
    SystemImplementations,
    SystemPlanningContext,
    SystemProposalBatch,
    execute_planning_systems,
};

use super::super::{
    combine_proposals,
    ActionProposal,
    ProposalKey,
};

//-----------------------------------------------------
// EmptySystem
//-----------------------------------------------------

struct EmptySystem;

impl<'a> ExecutableSystem<
    SystemPlanningContext<'a, ()>,
    (),
> for EmptySystem {
    fn execute(
        &self,
        _context: &mut SystemPlanningContext<'a, ()>,
    ) -> Result<(), ()> {
        Ok(())
    }
}

//-----------------------------------------------------
// Test implementations
//-----------------------------------------------------

type TestSystems = SystemImplementations<
    dyn for<'a> ExecutableSystem<
        SystemPlanningContext<'a, ()>,
        (),
    >,
>;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn test_simulation() -> Simulation {
    let registry = Arc::new(
        Registry::new(RegistryDefs::default()),
    );

    Simulation::new(World::new(registry))
}

fn test_planning(
    simulation: &mut Simulation,
) -> PlanningBatch<()> {
    let mut authority = NamespaceAuthority::new();

    let namespace = authority.allocate().unwrap().id();

    let actor = EntityId::new(namespace, 0);

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(0),
            ActionIntent::Wait,
        ),

        ActionBinding::new(
            ActionCode::new(1),
            ActionIntent::Wait,
        ),
    ])
    .unwrap();

    let ids: Vec<_> = [0, 1, 99]
        .into_iter()
        .map(|code| {
            simulation
                .submit_action(
                    ActionRequest::new(
                        actor,
                        ActionCode::new(code),
                    ),
                )
                .unwrap()
        })
        .collect();

    let batch = simulation.pending_batch().unwrap();

    let selection = StepSelection::new(
        &batch,
        ids,
    )
    .unwrap();

    let resolution = resolve_selection(
        simulation.world(),
        &selection,
        &vocabulary,
    );

    let preparation = prepare_batch(
        simulation.world().registry(),
        resolution,
    );

    plan_batch(
        preparation,
        |action| {
            if action.code() == ActionCode::new(0) {
                Ok(ActionPlanDecision::Proposed(vec![]))
            } else {
                Ok(ActionPlanDecision::Rejected(
                    ActionRejection::new(
                        "test:rule",
                        "test:rejected",
                        Payload::default(),
                    ),
                ))
            }
        },
    )
}

fn test_system_batch(
    simulation: &Simulation,
    planning: &PlanningBatch<()>,
) -> SystemProposalBatch {
    let key = SystemKey::new("test:environment").unwrap();

    let catalog = SystemCatalog::new([
        SystemDescriptor::new(
            key.clone(),
            [],
        ),
    ])
    .unwrap();

    let schedule = SystemSchedule::new(catalog).unwrap();

    let mut implementations = TestSystems::new();

    implementations
        .register(key, Box::new(EmptySystem))
        .unwrap();

    let bound = BoundSystemSchedule::new(
        &schedule,
        &implementations,
    )
    .unwrap();

    execute_planning_systems(
        &bound,
        simulation.world(),
        planning,
    )
    .unwrap()
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn combined_batch_preserves_action_and_system_provenance() {
    let mut simulation = test_simulation();

    let planning = test_planning(&mut simulation);

    let action_id = planning.results()[0]
        .as_ref()
        .unwrap()
        .id();

    let systems = test_system_batch(
        &simulation,
        &planning,
    );

    let batch = combine_proposals(
        planning,
        systems,
    )
    .unwrap();

    assert_eq!(
        batch.target_tick(),
        SimulationTick::new(1),
    );

    assert_eq!(batch.proposals().len(), 2);

    assert_eq!(
        batch.proposals()[0].key(),
        &ProposalKey::ActionAttempt(action_id),
    );

    assert_eq!(
        batch.proposals()[1].key(),
        &ProposalKey::System {
            system: SystemKey::new("test:environment").unwrap(),
            group: 0,
        },
    );

    assert!(batch.proposals()[0].changes().is_empty());
    assert!(batch.proposals()[1].changes().is_empty());
}

#[test]
fn combined_batch_preserves_rejections_and_failures() {
    let mut simulation = test_simulation();

    let planning = test_planning(&mut simulation);

    let systems = test_system_batch(
        &simulation,
        &planning,
    );

    let batch = combine_proposals(
        planning,
        systems,
    )
    .unwrap();

    let attempts = batch.attempts();

    assert_eq!(attempts.len(), 3);

    assert!(matches!(
        attempts[0].as_ref().unwrap().stage(),
        ActionProposal::Proposed(_),
    ));

    assert!(matches!(
        attempts[1].as_ref().unwrap().stage(),
        ActionProposal::Rejected {
            rejection,
            ..
        } if rejection.reason_code() == "test:rejected",
    ));

    assert!(matches!(
        attempts[2].as_ref().unwrap_err().stage(),
        AttemptPlanningError::Preparation(_),
    ));
}

#[test]
fn combining_proposals_preserves_simulation_state() {
    let mut simulation = test_simulation();

    let planning = test_planning(&mut simulation);

    let systems = test_system_batch(
        &simulation,
        &planning,
    );

    let before_pending = simulation
        .pending_attempts()
        .len();

    let batch = combine_proposals(
        planning,
        systems,
    )
    .unwrap();

    assert_eq!(batch.attempts().len(), 3);

    assert_eq!(simulation.tick(), SimulationTick::ZERO);

    assert_eq!(
        simulation.pending_attempts().len(),
        before_pending,
    );

    assert!(simulation.event_log().is_empty());
}