//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::actions::{
    ActionAttemptId,
    ActionBinding,
    ActionCode,
    ActionIntent,
    ActionRejection,
    ActionRequest,
    ActionVocabulary,
};

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::time::SimulationTick;

use crate::ripper::payload::Payload;

use crate::ripper::world::ids::EntityId;
use crate::ripper::world::world::World;

use super::super::Simulation;
use super::super::selection::StepSelection;
use super::super::resolution::resolve_selection;

use super::super::preparation::{
    prepare_batch,
    PreparationBatch,
};

use super::super::plan::ActionPlanDecision;

use super::super::planning::{
    plan_batch,
    AttemptPlanningError,
};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn preparation(
    codes: &[u8],
) -> (PreparationBatch, Vec<ActionAttemptId>) {
    let registry = Arc::new(
        Registry::new(RegistryDefs::default()),
    );

    let world = World::new(registry);

    let mut simulation = Simulation::new(world);

    let mut authority = NamespaceAuthority::new();

    let namespace = authority.allocate().unwrap().id();

    let actor = EntityId::new(namespace, 0);

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(0),
            ActionIntent::Wait,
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
fn planning_batch_preserves_tick_and_attempt_identity() {
    let (prepared, ids) = preparation(&[0, 0]);

    let planned = plan_batch(
        prepared,
        |_| {
            Ok::<_, ()>(
                ActionPlanDecision::Proposed(vec![]),
            )
        },
    );

    assert_eq!(
        planned.target_tick(),
        SimulationTick::new(1),
    );

    assert_eq!(planned.results().len(), 2);

    for (result, id) in planned.results().iter().zip(ids) {
        let attempt = result.as_ref().unwrap();

        assert_eq!(attempt.id(), id);

        assert_eq!(
            attempt.stage().decision(),
            &ActionPlanDecision::Proposed(vec![]),
        );
    }
}

#[test]
fn planning_batch_preserves_earlier_failures() {
    let (prepared, ids) = preparation(&[0, 99, 0]);

    let mut evaluations = 0;

    let planned = plan_batch(
        prepared,
        |_| {
            evaluations += 1;

            Ok::<_, ()>(
                ActionPlanDecision::Proposed(vec![]),
            )
        },
    );

    assert_eq!(evaluations, 2);
    assert_eq!(planned.results().len(), 3);

    let failure = planned.results()[1]
        .as_ref()
        .unwrap_err();

    assert_eq!(failure.id(), ids[1]);

    assert!(matches!(
        failure.stage(),
        AttemptPlanningError::Preparation(_),
    ));

    assert!(planned.results()[0].is_ok());
    assert!(planned.results()[2].is_ok());
}

#[test]
fn gameplay_rejection_is_a_valid_planning_result() {
    let (prepared, ids) = preparation(&[0]);

    let rejection = ActionRejection::new(
        "test:rule",
        "test:rejected",
        Payload::default(),
    );

    let planned = plan_batch(
        prepared,
        |_| {
            Ok::<_, ()>(
                ActionPlanDecision::Rejected(
                    rejection.clone(),
                ),
            )
        },
    );

    let attempt = planned.results()[0]
        .as_ref()
        .unwrap();

    assert_eq!(attempt.id(), ids[0]);

    assert_eq!(
        attempt.stage().decision(),
        &ActionPlanDecision::Rejected(rejection),
    );
}

#[test]
fn planning_failure_preserves_prepared_action() {
    let (prepared, ids) = preparation(&[0]);

    let planned = plan_batch(
        prepared,
        |_| Err("test planning failure"),
    );

    let failure = planned.results()[0]
        .as_ref()
        .unwrap_err();

    assert_eq!(failure.id(), ids[0]);

    match failure.stage() {
        AttemptPlanningError::Planning {
            action,
            error,
        } => {
            assert_eq!(
                action.code(),
                ActionCode::new(0),
            );

            assert_eq!(*error, "test planning failure");
        }

        AttemptPlanningError::Preparation(_) => {
            panic!("expected a planning failure");
        }
    }
}