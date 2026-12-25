//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::time::SimulationTick;

//-----------------------------------------------------
// EventStamp
//-----------------------------------------------------

/// Represents the chronological position of an event
/// within a simulation timeline.
///
/// Events are ordered first by simulation tick and then
/// by their sequence number within that tick.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
)]
pub struct EventStamp {
    tick: SimulationTick,
    sequence: u64,
}

//-----------------------------------------------------
// EventStamp impl
//-----------------------------------------------------

impl EventStamp {
    /// Creates an event stamp.
    pub const fn new(
        tick: SimulationTick,
        sequence: u64,
    ) -> Self {
        Self { tick, sequence }
    }

    /// Returns the simulation tick.
    pub const fn tick(self) -> SimulationTick {
        self.tick
    }

    /// Returns the sequence number within the tick.
    pub const fn sequence(self) -> u64 {
        self.sequence
    }
}