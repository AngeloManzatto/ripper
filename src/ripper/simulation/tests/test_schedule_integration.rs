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
    SelectionPolicy,
    SelectAll,
    StepSelection,
};

use crate::ripper::simulation::schedule::{
    SystemKey,
    SystemDescriptor,
    SystemCatalog,
    SystemSchedule,
};

use crate::ripper::world::ids::EntityId;
use crate::ripper::world::world::World;

//-----------------------------------------------------
// Test helpers
//-----------------------------------------------------

fn key(name: &str) -> SystemKey {
    SystemKey::new(name).unwrap()
}

fn test_world() -> World {
    let registry = Arc::new(
        Registry::new(RegistryDefs::default())
    );

    World::new(registry)
}

fn test_schedule() -> Arc<SystemSchedule> {
    let catalog = SystemCatalog::new([
        SystemDescriptor::new(
            key("base:doors"),
            [key("base:pressure_plates")],
        ),

        SystemDescriptor::new(
            key("base:movement"),
            [],
        ),

        SystemDescriptor::new(
            key("base:pressure_plates"),
            [key("base:movement")],
        ),
    ])
    .unwrap();

    Arc::new(SystemSchedule::new(catalog).unwrap())
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn simulation_starts_with_empty_default_schedule() {
    let simulation = Simulation::new(test_world());

    assert!(simulation.system_schedule().is_empty());

    assert!(
        simulation.system_schedule().catalog().is_empty()
    );
}

#[test]
fn simulation_preserves_configured_schedule() {
    let schedule = test_schedule();

    let simulation = Simulation::with_schedule(
        test_world(),
        Arc::clone(&schedule),
    );

    assert_eq!(
        simulation.system_schedule().order(),
        &[
            key("base:movement"),
            key("base:pressure_plates"),
            key("base:doors"),
        ]
    );

    assert!(std::ptr::eq(
        simulation.system_schedule(),
        schedule.as_ref(),
    ));
}

#[test]
fn independent_simulations_can_share_system_schedule() {
    let schedule = test_schedule();

    let first = Simulation::with_schedule(
        test_world(),
        Arc::clone(&schedule),
    );

    let second = Simulation::with_schedule(
        test_world(),
        Arc::clone(&schedule),
    );

    assert!(std::ptr::eq(
        first.system_schedule(),
        second.system_schedule(),
    ));

    assert_ne!(
        first.authority_id(),
        second.authority_id()
    );

    assert_ne!(
        first.world().authority_id(),
        second.world().authority_id()
    );
}

#[test]
fn configured_simulation_supports_step_selection() {
    let schedule = test_schedule();

    let mut simulation = Simulation::with_schedule(
        test_world(),
        Arc::clone(&schedule),
    );

    let mut authority = NamespaceAuthority::new();

    let actor = EntityId::new(
        authority.allocate().unwrap().id(),
        0,
    );

    let attempt = simulation
        .submit_action(
            ActionRequest::new(actor, ActionCode::new(7))
        )
        .unwrap();

    let batch = simulation.pending_batch().unwrap();

    let selected_ids = SelectAll.select(
        simulation.world(),
        &batch,
    );

    let selection = StepSelection::new(
        &batch,
        selected_ids,
    )
    .unwrap();

    assert_eq!(selection.selected().len(), 1);
    assert_eq!(selection.selected()[0].id(), attempt);

    assert!(selection.deferred().is_empty());

    assert_eq!(
        selection.target_tick(),
        SimulationTick::new(1)
    );

    assert_eq!(
        simulation.system_schedule().order(),
        schedule.order()
    );

    // Selection does not execute systems or commit time.
    assert_eq!(
        simulation.tick(),
        SimulationTick::ZERO
    );

    assert!(simulation.event_log().is_empty());
    assert_eq!(simulation.pending_attempts().len(), 1);
}

