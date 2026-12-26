//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashSet;
use std::sync::Arc;

use crate::ripper::actions::{
    ActionAttemptId,
    ActionCode,
    ActionRequest,
};

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::core::namespace::NamespaceAuthority;

use crate::ripper::simulation::{
    Simulation,
    StepBatch,
    StepSelection,
    StepSelectionError,
    SelectionPolicy,
    SelectAll,
};

use crate::ripper::world::ids::EntityId;
use crate::ripper::world::world::World;

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn test_simulation() -> Simulation {
    let registry = Arc::new(
        Registry::new(RegistryDefs::default())
    );

    Simulation::new(World::new(registry))
}

fn test_actor() -> EntityId {
    let mut authority = NamespaceAuthority::new();

    EntityId::new(
        authority.allocate().unwrap().id(),
        0,
    )
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn select_all_policy_selects_every_pending_attempt() {
    let mut simulation = test_simulation();

    let actor = test_actor();

    let first = simulation
        .submit_action(
            ActionRequest::new(actor, ActionCode::new(1))
        )
        .unwrap();

    let second = simulation
        .submit_action(
            ActionRequest::new(actor, ActionCode::new(2))
        )
        .unwrap();

    let batch = simulation.pending_batch().unwrap();

    let policy = SelectAll;

    let selected_ids = policy.select(
        simulation.world(),
        &batch,
    );

    let selection = StepSelection::new(
        &batch,
        selected_ids,
    )
    .unwrap();

    assert_eq!(selection.selected().len(), 2);
    assert!(selection.deferred().is_empty());

    assert_eq!(selection.selected()[0].id(), first);
    assert_eq!(selection.selected()[1].id(), second);
}

#[test]
fn select_all_policy_supports_empty_batch() {
    let simulation = test_simulation();

    let batch = simulation.pending_batch().unwrap();

    let selected_ids = SelectAll.select(
        simulation.world(),
        &batch,
    );

    assert!(selected_ids.is_empty());

    let selection = StepSelection::new(
        &batch,
        selected_ids,
    )
    .unwrap();

    assert!(selection.selected().is_empty());
    assert!(selection.deferred().is_empty());
}

//-----------------------------------------------------
// Test policy: FirstPerActor
//-----------------------------------------------------

struct FirstPerActor;

impl SelectionPolicy for FirstPerActor {
    fn select(
        &self,
        _world: &World,
        batch: &StepBatch<'_>,
    ) -> Vec<ActionAttemptId> {
        let mut actors = HashSet::new();

        batch
            .attempts()
            .iter()
            .filter(|attempt| {
                actors.insert(attempt.stage().actor())
            })
            .map(|attempt| attempt.id())
            .collect()
    }
}

#[test]
fn custom_policy_can_select_one_attempt_per_actor() {
    let mut simulation = test_simulation();

    let actor_a = test_actor();
    let actor_b = test_actor();

    let first = simulation
        .submit_action(
            ActionRequest::new(actor_a, ActionCode::new(1))
        )
        .unwrap();

    let second = simulation
        .submit_action(
            ActionRequest::new(actor_a, ActionCode::new(2))
        )
        .unwrap();

    let third = simulation
        .submit_action(
            ActionRequest::new(actor_b, ActionCode::new(3))
        )
        .unwrap();

    let batch = simulation.pending_batch().unwrap();

    let policy: &dyn SelectionPolicy = &FirstPerActor;

    let selected_ids = policy.select(
        simulation.world(),
        &batch,
    );

    let selection = StepSelection::new(
        &batch,
        selected_ids,
    )
    .unwrap();

    assert_eq!(selection.selected().len(), 2);
    assert_eq!(selection.deferred().len(), 1);

    assert_eq!(selection.selected()[0].id(), first);
    assert_eq!(selection.selected()[1].id(), third);

    assert_eq!(selection.deferred()[0].id(), second);
}

//-----------------------------------------------------
// Test policy: DuplicateSelection
//-----------------------------------------------------

struct DuplicateSelection;

impl SelectionPolicy for DuplicateSelection {
    fn select(
        &self,
        _world: &World,
        batch: &StepBatch<'_>,
    ) -> Vec<ActionAttemptId> {
        match batch.attempts().first() {
            Some(attempt) => {
                vec![attempt.id(), attempt.id()]
            }
            None => Vec::new(),
        }
    }
}

#[test]
fn invalid_policy_output_is_rejected() {
    let mut simulation = test_simulation();

    let id = simulation
        .submit_action(
            ActionRequest::new(
                test_actor(),
                ActionCode::new(7),
            )
        )
        .unwrap();

    let batch = simulation.pending_batch().unwrap();

    let selected_ids = DuplicateSelection.select(
        simulation.world(),
        &batch,
    );

    let error = StepSelection::new(
        &batch,
        selected_ids,
    )
    .unwrap_err();

    assert_eq!(
        error,
        StepSelectionError::DuplicateAttempt { id }
    );

    assert_eq!(simulation.pending_attempts().len(), 1);
}