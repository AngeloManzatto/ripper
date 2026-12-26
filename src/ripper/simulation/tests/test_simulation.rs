//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::core::time::SimulationTick;
use crate::ripper::simulation::Simulation;

use crate::ripper::world::world::World;
use crate::ripper::world::level::Level;

use crate::ripper::test_support::{empty, wall};

//-----------------------------------------------------
// Test helper
//-----------------------------------------------------

fn test_registry() -> Arc<Registry> {
    Arc::new(Registry::new(RegistryDefs {
        terrains: vec![empty(), wall()],
        ..Default::default()
    }))
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn simulation_starts_at_tick_zero() {
    let registry = test_registry();

    let world = World::new(registry);

    let simulation = Simulation::new(world);

    assert_eq!(
        simulation.tick(),
        SimulationTick::ZERO
    );
}

#[test]
fn simulation_preserves_world_identity_and_state() {
    let registry = test_registry();

    let level = Level::from_layout(
        "..#.",
        Arc::clone(&registry),
    )
    .unwrap();

    let mut world = World::new(registry);

    world.add_level(level).unwrap();

    let authority_id = world.authority_id();

    let simulation = Simulation::new(world);

    assert_eq!(
        simulation.world().authority_id(),
        authority_id
    );

    assert_eq!(
        simulation.world().level_count(),
        1
    );
}

#[test]
fn simulation_preserves_shared_content_registry() {
    let registry = test_registry();

    let world = World::new(
        Arc::clone(&registry),
    );

    let simulation = Simulation::new(world);

    assert!(std::ptr::eq(
        simulation.world().registry(),
        registry.as_ref(),
    ));
}

#[test]
fn simulation_starts_with_empty_event_log() {
    let world = World::new(test_registry());

    let simulation = Simulation::new(world);

    assert!(simulation.event_log().is_empty());

    assert_eq!(simulation.event_log().len(), 0);

    assert_eq!(
        simulation.tick(),
        SimulationTick::ZERO
    );
}

#[test]
fn simulation_has_independent_runtime_authority() {
    let world = World::new(test_registry());

    let world_authority = world.authority_id();

    let simulation = Simulation::new(world);

    assert_eq!(
        simulation.world().authority_id(),
        world_authority
    );

    assert_ne!(
        simulation.authority_id(),
        world_authority
    );
}

#[test]
fn independent_simulations_have_distinct_authorities() {
    let registry = test_registry();

    let first = Simulation::new(
        World::new(Arc::clone(&registry)),
    );

    let second = Simulation::new(
        World::new(Arc::clone(&registry)),
    );

    assert_ne!(
        first.authority_id(),
        second.authority_id()
    );

    assert!(first.event_log().is_empty());
    assert!(second.event_log().is_empty());

    // Both simulations may share the same content registry.
    assert!(std::ptr::eq(
        first.world().registry(),
        second.world().registry(),
    ));
}