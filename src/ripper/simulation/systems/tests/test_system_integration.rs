//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::actions::{
    ActionBinding,
    ActionCode,
    ActionIntent,
    ActionRequest,
    ActionVocabulary,
};

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::sprite::SpriteCell;

use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::{Offset, Position};
use crate::ripper::core::time::SimulationTick;

use crate::ripper::test_support::empty;

use crate::ripper::world::change::{
    RelocationChange,
    WorldChange,
};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::EntityId;
use crate::ripper::world::level::Level;
use crate::ripper::world::world::World;

use crate::ripper::world::spatial::index::build_solid_index;

use crate::ripper::world::spatial::movement::{
    assess_relative_movement,
    MovementAssessment,
    MovementAssessmentError,
};

use super::super::{
    BoundSystemSchedule,
    ExecutableSystem,
    SystemImplementations,
    SystemPlanningContext,
    SystemProposalBatch,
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
use super::super::super::planning::PlanningBatch;
use super::super::super::plan::ActionPlanDecision;

use super::super::super::native::{
    plan_native_batch,
    propose_movement,
    NativePlanningError,
};

use super::super::super::movement_policy::{
    MovementPolicy,
    MovementPolicyDecision,
};

//-----------------------------------------------------
// PermitMovement
//-----------------------------------------------------

struct PermitMovement;

impl MovementPolicy for PermitMovement {
    fn evaluate(
        &self,
        _world: &World,
        _assessment: &MovementAssessment,
    ) -> MovementPolicyDecision {
        MovementPolicyDecision::Permit
    }
}

//-----------------------------------------------------
// TestSystemError
//-----------------------------------------------------

#[derive(Debug)]
enum TestSystemError {
    Movement(MovementAssessmentError),
    UnexpectedContext,
}

//-----------------------------------------------------
// AutonomousMovement
//-----------------------------------------------------

struct AutonomousMovement {
    actor: EntityId,
    offset: Offset,
}

impl<'a> ExecutableSystem<
    SystemPlanningContext<'a, NativePlanningError>,
    TestSystemError,
> for AutonomousMovement {
    fn execute(
        &self,
        context: &mut SystemPlanningContext<
            'a,
            NativePlanningError,
        >,
    ) -> Result<(), TestSystemError> {
        let assessment = assess_relative_movement(
            context.world(),
            self.actor,
            self.offset,
        )
        .map_err(TestSystemError::Movement)?;

        for change in propose_movement(&assessment) {
            context.propose_change(change);
        }

        Ok(())
    }
}

//-----------------------------------------------------
// ObserveProposal
//-----------------------------------------------------

struct ObserveProposal {
    source: SystemKey,
    actor: EntityId,
    origin: Location,
}

impl<'a> ExecutableSystem<
    SystemPlanningContext<'a, NativePlanningError>,
    TestSystemError,
> for ObserveProposal {
    fn execute(
        &self,
        context: &mut SystemPlanningContext<
            'a,
            NativePlanningError,
        >,
    ) -> Result<(), TestSystemError> {
        let previous = context.previous_proposals();

        if previous.len() != 1
            || previous[0].source() != &self.source
            || previous[0].changes().len() != 1
        {
            return Err(TestSystemError::UnexpectedContext);
        }

        if context.world().get_component::<Location>(
            self.actor,
        ) != Some(&self.origin)
        {
            return Err(TestSystemError::UnexpectedContext);
        }

        Ok(())
    }
}

//-----------------------------------------------------
// Scenario
//-----------------------------------------------------

struct Scenario {
    simulation: Simulation,
    planning: PlanningBatch<NativePlanningError>,
    actor: EntityId,
    autonomous: EntityId,
    actor_origin: Location,
    autonomous_origin: Location,
}

//-----------------------------------------------------
// create_scenario
//-----------------------------------------------------

fn create_scenario() -> Scenario {
    let registry = Arc::new(
        Registry::new(RegistryDefs {
            terrains: vec![empty()],

            entities: vec![EntityDef::new(
                String::from("test:actor"),
                1,
                Grid::new(1, 1, SpriteCell::default()),
                Grid::new(1, 1, true),
            )],

            ..Default::default()
        }),
    );

    let def_id = registry
        .id_of::<EntityDef>("test:actor")
        .unwrap();

    let level = Level::from_layout(
        "...",
        Arc::clone(&registry),
    )
    .unwrap();

    let mut world = World::new(registry);

    let level_id = world.add_level(level).unwrap();

    let actor_origin = Location::new(
        level_id,
        Position::new(0, 0),
    );

    let autonomous_origin = Location::new(
        level_id,
        Position::new(0, 2),
    );

    let actor = world
        .spawn_entity(def_id, actor_origin)
        .unwrap();

    let autonomous = world
        .spawn_entity(def_id, autonomous_origin)
        .unwrap();

    let mut simulation = Simulation::new(world);

    let code = ActionCode::new(1);

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            code,
            ActionIntent::Move {
                offset: Offset::new(0, 1),
            },
        ),
    ])
    .unwrap();

    let id = simulation
        .submit_action(
            ActionRequest::new(actor, code),
        )
        .unwrap();

    let batch = simulation.pending_batch().unwrap();

    let selection = StepSelection::new(
        &batch,
        [id],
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

    let planning = plan_native_batch(
        simulation.world(),
        preparation,
        &PermitMovement,
    );

    Scenario {
        simulation,
        planning,
        actor,
        autonomous,
        actor_origin,
        autonomous_origin,
    }
}

//-----------------------------------------------------
// TestSystem
//-----------------------------------------------------

type TestSystem = dyn for<'a> ExecutableSystem<
    SystemPlanningContext<'a, NativePlanningError>,
    TestSystemError,
>;

//-----------------------------------------------------
// execute_test_systems
//-----------------------------------------------------

fn execute_test_systems(
    scenario: &Scenario,
    reverse_registration: bool,
) -> SystemProposalBatch {
    let movement = SystemKey::new(
        "test:z_autonomous_movement",
    )
    .unwrap();

    let observer = SystemKey::new(
        "test:a_observer",
    )
    .unwrap();

    let catalog = SystemCatalog::new([
        SystemDescriptor::new(
            movement.clone(),
            [],
        ),

        SystemDescriptor::new(
            observer.clone(),
            [movement.clone()],
        ),
    ])
    .unwrap();

    let schedule = SystemSchedule::new(catalog).unwrap();

    let mut entries: Vec<(SystemKey, Box<TestSystem>)> =
        vec![
            (
                movement.clone(),
                Box::new(AutonomousMovement {
                    actor: scenario.autonomous,
                    offset: Offset::new(0, -1),
                }),
            ),

            (
                observer,
                Box::new(ObserveProposal {
                    source: movement,
                    actor: scenario.autonomous,
                    origin: scenario.autonomous_origin,
                }),
            ),
        ];

    if reverse_registration {
        entries.reverse();
    }

    let mut implementations =
        SystemImplementations::<TestSystem>::new();

    for (key, implementation) in entries {
        implementations
            .register(key, implementation)
            .unwrap();
    }

    let bound = BoundSystemSchedule::new(
        &schedule,
        &implementations,
    )
    .unwrap();

    execute_planning_systems(
        &bound,
        scenario.simulation.world(),
        &scenario.planning,
    )
    .unwrap()
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn action_and_system_can_propose_same_destination() {
    let scenario = create_scenario();

    let world = scenario.simulation.world();

    let before_index = build_solid_index(world).unwrap();

    let destination = Location::new(
        scenario.actor_origin.level_id(),
        Position::new(0, 1),
    );

    let batch = execute_test_systems(
        &scenario,
        false,
    );

    let attempt = scenario.planning.results()[0]
        .as_ref()
        .unwrap();

    let ActionPlanDecision::Proposed(action_changes) =
        attempt.stage().decision()
    else {
        panic!("expected action proposal");
    };

    let expected_action = WorldChange::RelocateEntity(
        RelocationChange::new(
            scenario.actor,
            scenario.actor_origin,
            destination,
        )
        .unwrap(),
    );

    assert_eq!(
        action_changes.as_slice(),
        &[expected_action],
    );

    let expected_system = WorldChange::RelocateEntity(
        RelocationChange::new(
            scenario.autonomous,
            scenario.autonomous_origin,
            destination,
        )
        .unwrap(),
    );

    assert_eq!(batch.proposals().len(), 2);

    assert_eq!(
        batch.proposals()[0].changes(),
        &[expected_system],
    );

    assert!(batch.proposals()[1].changes().is_empty());

    assert_eq!(
        world.get_component::<Location>(scenario.actor),
        Some(&scenario.actor_origin),
    );

    assert_eq!(
        world.get_component::<Location>(scenario.autonomous),
        Some(&scenario.autonomous_origin),
    );

    assert_eq!(world.solid_index(), &before_index);

    assert_eq!(
        scenario.simulation.tick(),
        SimulationTick::ZERO,
    );

    assert!(scenario.simulation.event_log().is_empty());

    assert_eq!(
        scenario.simulation.pending_attempts().len(),
        1,
    );
}

#[test]
fn registration_order_does_not_change_system_proposals() {
    let scenario = create_scenario();

    let first = execute_test_systems(
        &scenario,
        false,
    );

    let second = execute_test_systems(
        &scenario,
        true,
    );

    assert_eq!(first, second);

    assert_eq!(
        first.target_tick(),
        SimulationTick::new(1),
    );

    assert_eq!(
        scenario.simulation.tick(),
        SimulationTick::ZERO,
    );
}

#[test]
fn autonomous_movement_preserves_assessment_error() {
    let scenario = create_scenario();

    let key = SystemKey::new("test:movement").unwrap();

    let offset = Offset::new(-1, 0);

    let system = AutonomousMovement {
        actor: scenario.autonomous,
        offset,
    };

    let mut context = SystemPlanningContext::new(
        &key,
        scenario.simulation.world(),
        &scenario.planning,
        &[],
    );

    let error = system
        .execute(&mut context)
        .unwrap_err();

    assert!(matches!(
        error,
        TestSystemError::Movement(
            MovementAssessmentError::UnrepresentableDestination {
                origin,
                offset: requested,
            },
        ) if origin == scenario.autonomous_origin
            && requested == offset
    ));

    assert!(context.proposed_changes().is_empty());
}