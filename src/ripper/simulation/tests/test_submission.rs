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

use crate::ripper::simulation::Simulation;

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

    let namespace = authority.allocate().unwrap().id();

    let actor = EntityId::new(namespace, 0);

    ActionRequest::new(
        actor,
        ActionCode::new(code),
    )
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn simulation_starts_without_pending_attempts() {
    let simulation = test_simulation();

    assert!(simulation.pending_attempts().is_empty());
}

#[test]
fn submission_preserves_request_and_attempt_identity() {
    let mut simulation = test_simulation();

    let request = test_request(7);

    let id = simulation
        .submit_action(request.clone())
        .unwrap();

    let pending = simulation.pending_attempts();

    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].id(), id);
    assert_eq!(pending[0].stage(), &request);
}

#[test]
fn repeated_submissions_have_independent_identities() {
    let mut simulation = test_simulation();

    let request = test_request(7);

    let first = simulation
        .submit_action(request.clone())
        .unwrap();

    let second = simulation
        .submit_action(request.clone())
        .unwrap();

    assert_ne!(first, second);
    assert_eq!(second.value(), first.value() + 1);

    let pending = simulation.pending_attempts();

    assert_eq!(pending.len(), 2);

    assert_eq!(pending[0].id(), first);
    assert_eq!(pending[1].id(), second);

    assert_eq!(pending[0].stage(), &request);
    assert_eq!(pending[1].stage(), &request);
}

#[test]
fn submitting_action_does_not_advance_simulation() {
    let mut simulation = test_simulation();

    simulation
        .submit_action(test_request(7))
        .unwrap();

    assert_eq!(
        simulation.tick(),
        SimulationTick::ZERO
    );

    assert!(simulation.event_log().is_empty());

    assert_eq!(simulation.pending_attempts().len(), 1);
}