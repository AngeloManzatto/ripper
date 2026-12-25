//-----------------------------------------------------
// SimulationTick
//-----------------------------------------------------

/// Represents a discrete step in the simulation's
/// logical timeline.
///
/// Independent of wall-clock time, rendering speed
/// and the number of processed actions.
#[derive(
    Debug,
    Default,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
)]
pub struct SimulationTick(u64);

//-----------------------------------------------------
// SimulationTick impl
//-----------------------------------------------------

impl SimulationTick {
    /// Represents the initial logical tick.
    pub const ZERO: Self = Self(0);

    /// Creates a simulation tick.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the underlying tick number.
    pub const fn value(self) -> u64 {
        self.0
    }

    /// Returns the next tick, or None if the logical
    /// counter has reached its maximum value.
    pub const fn checked_next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }
}