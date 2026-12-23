//-----------------------------------------------------
// ActionCode
//-----------------------------------------------------

/// Identifies an action within a configured action
/// vocabulary.
///
/// Supports 256 distinct numerical codes, from 0 to 255.
///
/// An action code has no intrinsic gameplay meaning.
/// Its interpretation is supplied by an action binding.
///
/// Does not indicate whether an action is available,
/// valid or executable in the current simulation state.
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
pub struct ActionCode {
    value: u8,
}

//-----------------------------------------------------
// ActionCode impl
//-----------------------------------------------------

impl ActionCode {
    /// Creates an action code from its numerical value.
    pub const fn new(value: u8) -> Self {
        Self { value }
    }

    /// Returns the numerical representation of the code.
    pub const fn value(self) -> u8 {
        self.value
    }
}