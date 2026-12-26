//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::actions::NativeAction;

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::sprite::SpriteCell;

use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::{Offset, Position};

use crate::ripper::test_support::{empty, wall};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::EntityId;
use crate::ripper::world::level::Level;
use crate::ripper::world::world::World;

use crate::ripper::world::spatial::index::build_solid_index;

use crate::ripper::world::spatial::movement::
    MovementAssessmentError;

use super::super::native::{
    assess_native_action,
    plan_wait,
    NativeActionAssessment,
    NativeActionAssessmentError,
};

use super::super::plan::ActionPlanDecision;

use crate::ripper::world::change::{
    RelocationChange,
    WorldChange,
};

use crate::ripper::world::spatial::movement::
    assess_relative_movement;

use super::super::native::propose_movement;

use crate::ripper::actions::ActionRejection;

use crate::ripper::payload::{
    Payload,
    RuntimeValue,
};

use crate::ripper::world::spatial::movement::
    MovementAssessment;

use super::super::movement_policy::{
    MovementPolicy,
    MovementPolicyDecision,
};

use super::super::native::plan_movement;

use crate::ripper::actions::{
    prepare_action,
    resolve_action,
    ActionBinding,
    ActionCode,
    ActionIntent,
    ActionRequest,
    ActionVocabulary,
    PreparedAction,
};

use super::super::native::{
    plan_native_action,
    NativePlanningError,
};

use crate::ripper::actions::ActionAttemptId;

use crate::ripper::core::time::SimulationTick;

use super::super::Simulation;
use super::super::selection::StepSelection;
use super::super::resolution::resolve_selection;

use super::super::preparation::{
    prepare_batch,
    PreparationBatch,
};

use super::super::planning::AttemptPlanningError;
use super::super::native::plan_native_batch;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn test_world() -> (World, EntityId, Location) {
    let registry = Arc::new(
        Registry::new(RegistryDefs {
            terrains: vec![empty(), wall()],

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
        "..#.",
        Arc::clone(&registry),
    )
    .unwrap();

    let mut world = World::new(registry);

    let level_id = world.add_level(level).unwrap();

    let origin = Location::new(
        level_id,
        Position::new(0, 1),
    );

    let actor = world
        .spawn_entity(def_id, origin)
        .unwrap();

    (world, actor, origin)
}

//-----------------------------------------------------
// Prepared action helper
//-----------------------------------------------------

fn prepare_test_action(
    world: &World,
    actor: EntityId,
    intent: ActionIntent,
) -> PreparedAction {
    let code = ActionCode::new(7);

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(code, intent),
    ])
    .unwrap();

    let request = ActionRequest::new(actor, code);

    let resolved = resolve_action(
        &vocabulary,
        request,
    )
    .unwrap();

    prepare_action(
        world.registry(),
        resolved,
    )
    .unwrap()
}

//-----------------------------------------------------
// Native batch helper
//-----------------------------------------------------

fn prepare_native_test_batch(
    simulation: &mut Simulation,
    actor: EntityId,
    codes: &[u8],
) -> (PreparationBatch, Vec<ActionAttemptId>) {
    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(0),
            ActionIntent::Wait,
        ),

        ActionBinding::new(
            ActionCode::new(1),
            ActionIntent::Move {
                offset: Offset::new(0, -1),
            },
        ),

        ActionBinding::new(
            ActionCode::new(2),
            ActionIntent::Move {
                offset: Offset::new(0, 1),
            },
        ),

        ActionBinding::new(
            ActionCode::new(3),
            ActionIntent::Move {
                offset: Offset::new(-1, 0),
            },
        ),
    ])
    .unwrap();

    let ids: Vec<ActionAttemptId> = codes
        .iter()
        .map(|code| {
            simulation
                .submit_action(
                    ActionRequest::new(
                        actor,
                        ActionCode::new(*code),
                    ),
                )
                .unwrap()
        })
        .collect();

    let batch = simulation.pending_batch().unwrap();

    let selection = StepSelection::new(
        &batch,
        ids.iter().copied(),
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

    (preparation, ids)
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn native_wait_assessment_preserves_world() {
    let (world, actor, origin) = test_world();

    let before_index = build_solid_index(&world).unwrap();

    let assessment = assess_native_action(
        &world,
        actor,
        &NativeAction::Wait,
    )
    .unwrap();

    assert_eq!(
        assessment,
        NativeActionAssessment::Wait { actor },
    );

    assert_eq!(
        world.get_component::<Location>(actor),
        Some(&origin),
    );

    assert_eq!(world.solid_index(), &before_index);
}

#[test]
fn native_movement_reports_terrain_without_rejection() {
    let (world, actor, origin) = test_world();

    let before_index = build_solid_index(&world).unwrap();

    let assessment = assess_native_action(
        &world,
        actor,
        &NativeAction::Move {
            offset: Offset::new(0, 1),
        },
    )
    .unwrap();

    let NativeActionAssessment::Move(movement) = assessment
    else {
        panic!("expected movement assessment");
    };

    assert_eq!(movement.entity_id, actor);
    assert_eq!(movement.origin, origin);

    assert_eq!(
        movement.destination.location,
        Location::new(
            origin.level_id(),
            Position::new(0, 2),
        ),
    );

    assert_eq!(
        movement.destination.terrain_obstructions.len(),
        1,
    );

    assert_eq!(
        world.get_component::<Location>(actor),
        Some(&origin),
    );

    assert_eq!(world.solid_index(), &before_index);
}

#[test]
fn native_assessment_rejects_unknown_actor_identity() {
    let (mut world, actor, _) = test_world();

    assert!(world.despawn_entity(actor).is_some());

    let actions = [
        NativeAction::Wait,
        NativeAction::Move {
            offset: Offset::new(0, 1),
        },
    ];

    for action in actions {
        let result = assess_native_action(
            &world,
            actor,
            &action,
        );

        assert!(matches!(
            result,
            Err(
                NativeActionAssessmentError::UnknownActor(id)
            ) if id == actor
        ));
    }
}

#[test]
fn native_assessment_preserves_spatial_errors() {
    let (world, actor, origin) = test_world();

    let offset = Offset::new(-1, 0);

    let result = assess_native_action(
        &world,
        actor,
        &NativeAction::Move { offset },
    );

    assert!(matches!(
        result,
        Err(
            NativeActionAssessmentError::Movement(
                MovementAssessmentError::UnrepresentableDestination {
                    origin: previous,
                    offset: requested,
                },
            ),
        ) if previous == origin && requested == offset
    ));

    assert_eq!(
        world.get_component::<Location>(actor),
        Some(&origin),
    );
}

#[test]
fn wait_planning_proposes_no_world_changes() {
    let (world, actor, _) = test_world();

    let decision = plan_wait(
        &world,
        actor,
    )
    .unwrap();

    assert_eq!(
        decision,
        ActionPlanDecision::Proposed(vec![]),
    );
}

#[test]
fn wait_planning_preserves_world_state() {
    let (world, actor, origin) = test_world();

    let before_index = build_solid_index(&world).unwrap();

    let before_entity_count = world.entity_count();

    plan_wait(&world, actor).unwrap();

    assert_eq!(
        world.get_component::<Location>(actor),
        Some(&origin),
    );

    assert_eq!(
        world.entity_count(),
        before_entity_count,
    );

    assert_eq!(
        world.solid_index(),
        &before_index,
    );
}

#[test]
fn wait_planning_preserves_unknown_actor_failure() {
    let (mut world, actor, _) = test_world();

    assert!(world.despawn_entity(actor).is_some());

    let result = plan_wait(
        &world,
        actor,
    );

    assert!(matches!(
        result,
        Err(
            NativeActionAssessmentError::UnknownActor(id)
        ) if id == actor
    ));
}

#[test]
fn movement_proposal_contains_relocation_change() {
    let (world, actor, origin) = test_world();

    let assessment = assess_relative_movement(
        &world,
        actor,
        Offset::new(0, -1),
    )
    .unwrap();

    let changes = propose_movement(&assessment);

    let destination = Location::new(
        origin.level_id(),
        Position::new(0, 0),
    );

    let expected = WorldChange::RelocateEntity(
        RelocationChange::new(
            actor,
            origin,
            destination,
        )
        .unwrap(),
    );

    assert_eq!(changes, vec![expected]);
}

#[test]
fn movement_proposal_does_not_apply_collision_policy() {
    let (world, actor, origin) = test_world();

    let before_index = build_solid_index(&world).unwrap();

    let assessment = assess_relative_movement(
        &world,
        actor,
        Offset::new(0, 1),
    )
    .unwrap();

    assert_eq!(
        assessment.destination.terrain_obstructions.len(),
        1,
    );

    let changes = propose_movement(&assessment);

    let expected = WorldChange::RelocateEntity(
        RelocationChange::new(
            actor,
            origin,
            assessment.destination.location,
        )
        .unwrap(),
    );

    assert_eq!(changes, vec![expected]);

    assert_eq!(
        world.get_component::<Location>(actor),
        Some(&origin),
    );

    assert_eq!(
        world.solid_index(),
        &before_index,
    );
}

#[test]
fn zero_offset_movement_proposes_no_changes() {
    let (world, actor, origin) = test_world();

    let assessment = assess_relative_movement(
        &world,
        actor,
        Offset::new(0, 0),
    )
    .unwrap();

    assert_eq!(
        assessment.destination.location,
        origin,
    );

    let changes = propose_movement(&assessment);

    assert!(changes.is_empty());
}

//-----------------------------------------------------
// Test movement policies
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

struct BlockTerrain;

impl MovementPolicy for BlockTerrain {
    fn evaluate(
        &self,
        _world: &World,
        assessment: &MovementAssessment,
    ) -> MovementPolicyDecision {
        if assessment
            .destination
            .terrain_obstructions
            .is_empty()
        {
            MovementPolicyDecision::Permit
        } else {
            let evidence = Payload::new([
                (
                    "destination",
                    RuntimeValue::Location(
                        assessment.destination.location,
                    ),
                ),
            ])
            .unwrap();

            MovementPolicyDecision::Reject(
                ActionRejection::new(
                    "test:terrain_rule",
                    "test:terrain_obstruction",
                    evidence,
                ),
            )
        }
    }
}

#[test]
fn movement_policy_can_permit_obstructed_destination() {
    let (world, actor, _) = test_world();

    let assessment = assess_relative_movement(
        &world,
        actor,
        Offset::new(0, 1),
    )
    .unwrap();

    assert_eq!(
        assessment.destination.terrain_obstructions.len(),
        1,
    );

    let decision = plan_movement(
        &world,
        &assessment,
        &PermitMovement,
    );

    assert_eq!(
        decision,
        ActionPlanDecision::Proposed(
            propose_movement(&assessment),
        ),
    );
}

#[test]
fn movement_policy_can_reject_obstructed_destination() {
    let (world, actor, _) = test_world();

    let assessment = assess_relative_movement(
        &world,
        actor,
        Offset::new(0, 1),
    )
    .unwrap();

    let decision = plan_movement(
        &world,
        &assessment,
        &BlockTerrain,
    );

    let ActionPlanDecision::Rejected(rejection) = decision
    else {
        panic!("expected movement rejection");
    };

    assert_eq!(
        rejection.source_rule(),
        "test:terrain_rule",
    );

    assert_eq!(
        rejection.reason_code(),
        "test:terrain_obstruction",
    );

    assert_eq!(
        rejection.evidence().get("destination"),
        Some(&RuntimeValue::Location(
            assessment.destination.location,
        )),
    );
}

#[test]
fn movement_policy_can_permit_unobstructed_destination() {
    let (world, actor, _) = test_world();

    let assessment = assess_relative_movement(
        &world,
        actor,
        Offset::new(0, -1),
    )
    .unwrap();

    let decision = plan_movement(
        &world,
        &assessment,
        &BlockTerrain,
    );

    assert_eq!(
        decision,
        ActionPlanDecision::Proposed(
            propose_movement(&assessment),
        ),
    );
}

#[test]
fn movement_policy_evaluation_preserves_world() {
    let (world, actor, origin) = test_world();

    let before_index = build_solid_index(&world).unwrap();

    let assessment = assess_relative_movement(
        &world,
        actor,
        Offset::new(0, 1),
    )
    .unwrap();

    plan_movement(
        &world,
        &assessment,
        &PermitMovement,
    );

    plan_movement(
        &world,
        &assessment,
        &BlockTerrain,
    );

    assert_eq!(
        world.get_component::<Location>(actor),
        Some(&origin),
    );

    assert_eq!(
        world.solid_index(),
        &before_index,
    );
}

#[test]
fn prepared_native_wait_produces_empty_proposal() {
    let (world, actor, _) = test_world();

    let action = prepare_test_action(
        &world,
        actor,
        ActionIntent::Wait,
    );

    let decision = plan_native_action(
        &world,
        &action,
        &BlockTerrain,
    )
    .unwrap();

    assert_eq!(
        decision,
        ActionPlanDecision::Proposed(vec![]),
    );
}

#[test]
fn prepared_native_movement_proposes_relocation() {
    let (world, actor, origin) = test_world();

    let action = prepare_test_action(
        &world,
        actor,
        ActionIntent::Move {
            offset: Offset::new(0, -1),
        },
    );

    let decision = plan_native_action(
        &world,
        &action,
        &BlockTerrain,
    )
    .unwrap();

    let destination = Location::new(
        origin.level_id(),
        Position::new(0, 0),
    );

    let expected = WorldChange::RelocateEntity(
        RelocationChange::new(
            actor,
            origin,
            destination,
        )
        .unwrap(),
    );

    assert_eq!(
        decision,
        ActionPlanDecision::Proposed(vec![expected]),
    );

    assert_eq!(
        world.get_component::<Location>(actor),
        Some(&origin),
    );
}

#[test]
fn prepared_native_movement_preserves_policy_rejection() {
    let (world, actor, _) = test_world();

    let action = prepare_test_action(
        &world,
        actor,
        ActionIntent::Move {
            offset: Offset::new(0, 1),
        },
    );

    let decision = plan_native_action(
        &world,
        &action,
        &BlockTerrain,
    )
    .unwrap();

    let ActionPlanDecision::Rejected(rejection) = decision
    else {
        panic!("expected movement rejection");
    };

    assert_eq!(
        rejection.reason_code(),
        "test:terrain_obstruction",
    );
}

#[test]
fn prepared_native_action_preserves_assessment_failure() {
    let (mut world, actor, _) = test_world();

    let action = prepare_test_action(
        &world,
        actor,
        ActionIntent::Wait,
    );

    assert!(world.despawn_entity(actor).is_some());

    let result = plan_native_action(
        &world,
        &action,
        &PermitMovement,
    );

    assert!(matches!(
        result,
        Err(
            NativePlanningError::Assessment(
                NativeActionAssessmentError::UnknownActor(id),
            ),
        ) if id == actor
    ));
}

//-----------------------------------------------------
// BoundaryAwareMovement
//-----------------------------------------------------

struct BoundaryAwareMovement;

impl MovementPolicy for BoundaryAwareMovement {
    fn evaluate(
        &self,
        world: &World,
        assessment: &MovementAssessment,
    ) -> MovementPolicyDecision {
        BlockTerrain.evaluate(world, assessment)
    }

    fn reject_assessment_failure(
        &self,
        _world: &World,
        _actor: EntityId,
        _offset: Offset,
        error: &MovementAssessmentError,
    ) -> Option<ActionRejection> {
        match error {
            MovementAssessmentError::UnrepresentableDestination {
                origin,
                ..
            } => {
                let evidence = Payload::new([
                    ("origin", RuntimeValue::Location(*origin)),
                ])
                .unwrap();

                Some(ActionRejection::new(
                    "test:boundary_rule",
                    "test:unrepresentable_destination",
                    evidence,
                ))
            }

            _ => None,
        }
    }
}

#[test]
fn native_batch_supports_mixed_planning_results() {
    let (world, actor, _) = test_world();

    let mut simulation = Simulation::new(world);

    let (preparation, ids) = prepare_native_test_batch(
        &mut simulation,
        actor,
        &[0, 1, 2, 3, 99],
    );

    let planned = plan_native_batch(
        simulation.world(),
        preparation,
        &BoundaryAwareMovement,
    );

    assert_eq!(
        planned.target_tick(),
        SimulationTick::new(1),
    );

    let results = planned.results();

    assert_eq!(results.len(), 5);

    for (result, expected_id) in results.iter().zip(ids) {
        let id = match result {
            Ok(attempt) => attempt.id(),
            Err(attempt) => attempt.id(),
        };

        assert_eq!(id, expected_id);
    }

    let wait = results[0].as_ref().unwrap();

    assert_eq!(
        wait.stage().decision(),
        &ActionPlanDecision::Proposed(vec![]),
    );

    let movement = results[1].as_ref().unwrap();

    assert!(matches!(
        movement.stage().decision(),
        ActionPlanDecision::Proposed(changes)
            if changes.len() == 1
    ));

    let wall = results[2].as_ref().unwrap();

    assert!(matches!(
        wall.stage().decision(),
        ActionPlanDecision::Rejected(rejection)
            if rejection.reason_code()
                == "test:terrain_obstruction"
    ));

    let boundary = results[3].as_ref().unwrap();

    assert!(matches!(
        boundary.stage().decision(),
        ActionPlanDecision::Rejected(rejection)
            if rejection.reason_code()
                == "test:unrepresentable_destination"
    ));

    let failure = results[4].as_ref().unwrap_err();

    assert!(matches!(
        failure.stage(),
        AttemptPlanningError::Preparation(_),
    ));
}

#[test]
fn native_batch_preserves_unhandled_assessment_failure() {
    let (world, actor, _) = test_world();

    let mut simulation = Simulation::new(world);

    let (preparation, ids) = prepare_native_test_batch(
        &mut simulation,
        actor,
        &[3],
    );

    let planned = plan_native_batch(
        simulation.world(),
        preparation,
        &BlockTerrain,
    );

    let failure = planned.results()[0]
        .as_ref()
        .unwrap_err();

    assert_eq!(failure.id(), ids[0]);

    assert!(matches!(
        failure.stage(),
        AttemptPlanningError::Planning {
            error: NativePlanningError::Assessment(
                NativeActionAssessmentError::Movement(
                    MovementAssessmentError::UnrepresentableDestination {
                        ..
                    },
                ),
            ),
            ..
        },
    ));
}

#[test]
fn native_batch_planning_preserves_simulation_state() {
    let (world, actor, origin) = test_world();

    let mut simulation = Simulation::new(world);

    let (preparation, _) = prepare_native_test_batch(
        &mut simulation,
        actor,
        &[0, 1, 2, 3],
    );

    let before_index = build_solid_index(
        simulation.world(),
    )
    .unwrap();

    let before_tick = simulation.tick();

    let before_pending = simulation
        .pending_attempts()
        .len();

    let planned = plan_native_batch(
        simulation.world(),
        preparation,
        &BoundaryAwareMovement,
    );

    assert_eq!(planned.results().len(), 4);

    assert_eq!(
        simulation.world().get_component::<Location>(actor),
        Some(&origin),
    );

    assert_eq!(
        simulation.world().solid_index(),
        &before_index,
    );

    assert_eq!(simulation.tick(), before_tick);

    assert_eq!(
        simulation.pending_attempts().len(),
        before_pending,
    );

    assert!(simulation.event_log().is_empty());
}