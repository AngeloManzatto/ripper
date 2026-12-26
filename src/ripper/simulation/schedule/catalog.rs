//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use super::{
    SystemKey,
    SystemDescriptor,
};

//-----------------------------------------------------
// SystemCatalogError
//-----------------------------------------------------

/// Describes an invalid system catalog declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemCatalogError {
    DuplicateSystem {
        key: SystemKey,
    },

    UnknownDependency {
        system: SystemKey,
        dependency: SystemKey,
    },

    SelfDependency {
        system: SystemKey,
    },
}

//-----------------------------------------------------
// SystemCatalog
//-----------------------------------------------------

/// Collection of uniquely identified simulation
/// system descriptors.
///
/// Validates dependency references independently
/// of the final execution order.
#[derive(Debug, Default)]
pub struct SystemCatalog {
    systems: BTreeMap<SystemKey, SystemDescriptor>,
}

//-----------------------------------------------------
// SystemCatalog impl
//-----------------------------------------------------

impl SystemCatalog {
    /// Creates and validates a system catalog.
    pub fn new(
        descriptors: impl IntoIterator<Item = SystemDescriptor>,
    ) -> Result<Self, SystemCatalogError> {
        let mut systems = BTreeMap::new();

        // Register all system descriptors.
        for descriptor in descriptors {
            let key = descriptor.key().clone();

            match systems.entry(key) {
                Entry::Vacant(entry) => {
                    entry.insert(descriptor);
                }

                Entry::Occupied(entry) => {
                    return Err(
                        SystemCatalogError::DuplicateSystem {
                            key: entry.key().clone(),
                        }
                    );
                }
            }
        }

        // Validate dependencies after every system
        // has been registered.
        for (key, descriptor) in &systems {
            for dependency in descriptor.dependencies() {
                if dependency == key {
                    return Err(
                        SystemCatalogError::SelfDependency {
                            system: key.clone(),
                        }
                    );
                }

                if !systems.contains_key(dependency) {
                    return Err(
                        SystemCatalogError::UnknownDependency {
                            system: key.clone(),
                            dependency: dependency.clone(),
                        }
                    );
                }
            }
        }

        Ok(Self { systems })
    }

    /// Returns the number of registered systems.
    pub fn len(&self) -> usize {
        self.systems.len()
    }

    /// Returns whether the catalog contains no systems.
    pub fn is_empty(&self) -> bool {
        self.systems.is_empty()
    }

    /// Returns a system descriptor by its identity.
    pub fn get(
        &self,
        key: &SystemKey,
    ) -> Option<&SystemDescriptor> {
        self.systems.get(key)
    }

    /// Returns whether a system is registered.
    pub fn contains(&self, key: &SystemKey) -> bool {
        self.systems.contains_key(key)
    }

    /// Iterates through descriptors in system key order.
    ///
    /// This order does not represent execution priority.
    pub fn iter(
        &self,
    ) -> impl Iterator<Item = &SystemDescriptor> + '_ {
        self.systems.values()
    }
}