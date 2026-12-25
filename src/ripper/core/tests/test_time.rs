//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::time::SimulationTick;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn simulation_tick_preserves_value() {
    let tick = SimulationTick::new(42);

    assert_eq!(tick.value(), 42);
}

#[test]
fn simulation_tick_defaults_to_zero() {
    assert_eq!(
        SimulationTick::default(),
        SimulationTick::ZERO
    );

    assert_eq!(SimulationTick::ZERO.value(), 0);
}

#[test]
fn simulation_ticks_are_ordered() {
    let first = SimulationTick::new(10);
    let second = SimulationTick::new(20);

    assert!(first < second);
    assert!(second > first);
}

#[test]
fn simulation_tick_advances() {
    let tick = SimulationTick::new(42);

    assert_eq!(
        tick.checked_next(),
        Some(SimulationTick::new(43))
    );
}

#[test]
fn simulation_tick_does_not_overflow() {
    let tick = SimulationTick::new(u64::MAX);

    assert_eq!(tick.checked_next(), None);
}