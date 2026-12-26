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
    StepBatch,
    StepBatchError,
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
fn empty_batch_targets_next_simulation_tick() {
    let simulation = test_simulation();

    let batch = simulation.pending_batch().unwrap();

    assert_eq!(
        batch.target_tick(),
        SimulationTick::new(1)
    );

    assert!(batch.is_empty());
    assert_eq!(batch.len(), 0);
}

#[test]
fn batch_preserves_attempt_identities_and_order() {
    let mut simulation = test_simulation();

    let first = simulation
        .submit_action(test_request(7))
        .unwrap();

    let second = simulation
        .submit_action(test_request(8))
        .unwrap();

    let batch = simulation.pending_batch().unwrap();

    assert_eq!(batch.len(), 2);

    assert_eq!(batch.attempts()[0].id(), first);
    assert_eq!(batch.attempts()[1].id(), second);

    assert_eq!(
        batch.attempts()[0].stage().code(),
        ActionCode::new(7)
    );

    assert_eq!(
        batch.attempts()[1].stage().code(),
        ActionCode::new(8)
    );

    // The batch borrows the original collection.
    assert!(std::ptr::eq(
        batch.attempts(),
        simulation.pending_attempts(),
    ));
}

#[test]
fn inspecting_batch_does_not_commit_simulation_step() {
    let mut simulation = test_simulation();

    let id = simulation
        .submit_action(test_request(7))
        .unwrap();

    let first = simulation.pending_batch().unwrap();
    let second = simulation.pending_batch().unwrap();

    assert_eq!(
        first.target_tick(),
        second.target_tick()
    );

    assert_eq!(first.attempts(), second.attempts());

    assert_eq!(
        simulation.tick(),
        SimulationTick::ZERO
    );

    assert!(simulation.event_log().is_empty());

    assert_eq!(simulation.pending_attempts().len(), 1);
    assert_eq!(simulation.pending_attempts()[0].id(), id);
}

#[test]
fn step_batch_rejects_tick_overflow() {
    let result = StepBatch::for_next_tick(
        SimulationTick::new(u64::MAX),
        &[],
    );

    assert_eq!(
        result.unwrap_err(),
        StepBatchError::TickExhausted
    );
}