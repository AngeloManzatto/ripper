//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::time::SimulationTick;
use crate::ripper::events::EventStamp;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn event_stamp_preserves_tick_and_sequence() {
    let tick = SimulationTick::new(42);

    let stamp = EventStamp::new(tick, 7);

    assert_eq!(stamp.tick(), tick);
    assert_eq!(stamp.sequence(), 7);
}

#[test]
fn event_stamps_are_ordered_within_same_tick() {
    let tick = SimulationTick::new(42);

    let first = EventStamp::new(tick, 2);
    let second = EventStamp::new(tick, 5);

    assert!(first < second);
    assert!(second > first);
}

#[test]
fn event_tick_takes_priority_over_sequence() {
    let first = EventStamp::new(
        SimulationTick::new(42),
        u64::MAX,
    );

    let second = EventStamp::new(
        SimulationTick::new(43),
        0,
    );

    assert!(first < second);
}

#[test]
fn event_stamps_can_be_sorted_chronologically() {
    let first = EventStamp::new(
        SimulationTick::new(10),
        0,
    );

    let second = EventStamp::new(
        SimulationTick::new(10),
        1,
    );

    let third = EventStamp::new(
        SimulationTick::new(11),
        0,
    );

    let mut stamps = [third, first, second];

    stamps.sort();

    assert_eq!(stamps, [first, second, third]);
}