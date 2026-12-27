//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;

use super::super::schedule::SystemKey;

//-----------------------------------------------------
// DuplicateSystemImplementation
//-----------------------------------------------------

/// Returned when a system identity already has a
/// registered implementation.
///
/// Preserves ownership of the rejected implementation.
pub struct DuplicateSystemImplementation<S: ?Sized> {
    pub key: SystemKey,
    pub implementation: Box<S>,
}

//-----------------------------------------------------
// DuplicateSystemImplementation Debug
//-----------------------------------------------------

impl<S: ?Sized> fmt::Debug
    for DuplicateSystemImplementation<S>
{
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.debug_struct("DuplicateSystemImplementation")
            .field("key", &self.key)
            .finish_non_exhaustive()
    }
}

//-----------------------------------------------------
// SystemImplementations
//-----------------------------------------------------

/// Stores system implementations under unique
/// symbolic system identities.
///
/// Does not establish execution order or execute
/// the registered systems.
pub struct SystemImplementations<S: ?Sized> {
    implementations: BTreeMap<SystemKey, Box<S>>,
}

//-----------------------------------------------------
// SystemImplementations impl
//-----------------------------------------------------

impl<S: ?Sized> SystemImplementations<S> {
    /// Creates an empty implementation collection.
    pub fn new() -> Self {
        Self {
            implementations: BTreeMap::new(),
        }
    }

    /// Registers an implementation under a system key.
    ///
    /// Existing implementations are never overwritten.
    pub fn register(
        &mut self,
        key: SystemKey,
        implementation: Box<S>,
    ) -> Result<(), DuplicateSystemImplementation<S>> {
        match self.implementations.entry(key) {
            Entry::Vacant(entry) => {
                entry.insert(implementation);

                Ok(())
            }

            Entry::Occupied(entry) => {
                Err(DuplicateSystemImplementation {
                    key: entry.key().clone(),
                    implementation,
                })
            }
        }
    }

    /// Returns the implementation associated with a key.
    pub fn get(&self, key: &SystemKey) -> Option<&S> {
        self.implementations
            .get(key)
            .map(Box::as_ref)
    }

    /// Returns whether an implementation is registered.
    pub fn contains(&self, key: &SystemKey) -> bool {
        self.implementations.contains_key(key)
    }

    /// Returns the number of registered implementations.
    pub fn len(&self) -> usize {
        self.implementations.len()
    }

    /// Returns whether the collection is empty.
    pub fn is_empty(&self) -> bool {
        self.implementations.is_empty()
    }

    /// Iterates through registered keys in lexical order.
    ///
    /// This order does not represent execution priority.
    pub fn keys(
        &self,
    ) -> impl Iterator<Item = &SystemKey> + '_ {
        self.implementations.keys()
    }
}

//-----------------------------------------------------
// SystemImplementations Default
//-----------------------------------------------------

impl<S: ?Sized> Default for SystemImplementations<S> {
    fn default() -> Self {
        Self::new()
    }
}