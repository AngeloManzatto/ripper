//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::actions::{
    ActionCode,
    ActionRequest,
};

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::time::SimulationTick;

use crate::ripper::simulation::{
    Simulation,
    StepSelection,
    StepSelectionError,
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

fn test_request(code: u8) -> ActionRequest {
    let mut authority = NamespaceAuthority::new();

    let actor = EntityId::new(
        authority.allocate().unwrap().id(),
        0,
    );

    ActionRequest::new(
        actor,
        ActionCode::new(code),
    )
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn selection_partitions_pending_attempts() {
    let mut simulation = test_simulation();

    let first = simulation
        .submit_action(test_request(1))
        .unwrap();

    let second = simulation
        .submit_action(test_request(2))
        .unwrap();

    let third = simulation
        .submit_action(test_request(3))
        .unwrap();

    let batch = simulation.pending_batch().unwrap();

    let selection = StepSelection::new(
        &batch,
        [third, first],
    )
    .unwrap();

    assert_eq!(
        selection.target_tick(),
        SimulationTick::new(1)
    );

    assert_eq!(selection.selected().len(), 2);
    assert_eq!(selection.deferred().len(), 1);

    assert_eq!(selection.selected()[0].id(), first);
    assert_eq!(selection.selected()[1].id(), third);

    assert_eq!(selection.deferred()[0].id(), second);
}

#[test]
fn selection_rejects_duplicate_attempts() {
    let mut simulation = test_simulation();

    let id = simulation
        .submit_action(test_request(7))
        .unwrap();

    let batch = simulation.pending_batch().unwrap();

    let error = StepSelection::new(
        &batch,
        [id, id],
    )
    .unwrap_err();

    assert_eq!(
        error,
        StepSelectionError::DuplicateAttempt { id }
    );

    assert_eq!(simulation.pending_attempts().len(), 1);
}

#[test]
fn selection_rejects_attempt_from_another_simulation() {
    let mut first_simulation = test_simulation();
    let mut second_simulation = test_simulation();

    let local = first_simulation
        .submit_action(test_request(7))
        .unwrap();

    let foreign = second_simulation
        .submit_action(test_request(7))
        .unwrap();

    assert_eq!(local.value(), foreign.value());

    let batch = first_simulation
        .pending_batch()
        .unwrap();

    let error = StepSelection::new(
        &batch,
        [foreign],
    )
    .unwrap_err();

    assert_eq!(
        error,
        StepSelectionError::UnknownAttempt {
            id: foreign,
        }
    );
}

#[test]
fn empty_selection_defers_all_pending_attempts() {
    let mut simulation = test_simulation();

    let first = simulation
        .submit_action(test_request(1))
        .unwrap();

    let second = simulation
        .submit_action(test_request(2))
        .unwrap();

    let batch = simulation.pending_batch().unwrap();

    let selection = StepSelection::new(
        &batch,
        [],
    )
    .unwrap();

    assert!(selection.selected().is_empty());

    assert_eq!(selection.deferred().len(), 2);

    assert_eq!(selection.deferred()[0].id(), first);
    assert_eq!(selection.deferred()[1].id(), second);

    assert_eq!(simulation.pending_attempts().len(), 2);

    assert_eq!(
        simulation.tick(),
        SimulationTick::ZERO
    );
}