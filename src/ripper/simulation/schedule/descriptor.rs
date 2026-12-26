//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeSet;

//-----------------------------------------------------
// SystemKeyError
//-----------------------------------------------------

/// Describes an invalid simulation system key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemKeyError {
    Empty,
    ContainsWhitespace,
}

//-----------------------------------------------------
// SystemKey
//-----------------------------------------------------

/// Symbolic identity of a system within a simulation
/// schedule.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
)]
pub struct SystemKey(String);

//-----------------------------------------------------
// SystemKey impl
//-----------------------------------------------------

impl SystemKey {
    /// Creates a system key.
    pub fn new(
        value: impl Into<String>,
    ) -> Result<Self, SystemKeyError> {
        let value = value.into();

        if value.is_empty() {
            return Err(SystemKeyError::Empty);
        }

        if value.chars().any(char::is_whitespace) {
            return Err(SystemKeyError::ContainsWhitespace);
        }

        Ok(Self(value))
    }

    /// Returns the symbolic system identity.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

//-----------------------------------------------------
// SystemDescriptor
//-----------------------------------------------------

/// Describes a simulation system and the systems that
/// must complete before it can be executed.
///
/// Does not contain the system's actual implementation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SystemDescriptor {
    key: SystemKey,
    dependencies: BTreeSet<SystemKey>,
}

//-----------------------------------------------------
// SystemDescriptor impl
//-----------------------------------------------------

impl SystemDescriptor {
    /// Creates a system descriptor with its declared
    /// dependencies.
    pub fn new(
        key: SystemKey,
        dependencies: impl IntoIterator<Item = SystemKey>,
    ) -> Self {
        Self {
            key,
            dependencies: dependencies
                .into_iter()
                .collect(),
        }
    }

    /// Returns the system identity.
    pub fn key(&self) -> &SystemKey {
        &self.key
    }

    /// Returns the systems that must precede this one.
    pub fn dependencies(&self) -> &BTreeSet<SystemKey> {
        &self.dependencies
    }
}