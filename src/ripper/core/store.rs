//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeMap;

use crate::ripper::core::runtime_id::{
    RuntimeId,
    IdAllocator,
};

//-----------------------------------------------------
// Store
//-----------------------------------------------------

///
/// # Examples
///
/// ```
/// use ripper::ripper::core::store::Store;
///
/// struct Entity;
///
/// let mut store = Store::<String>::new();
///
/// let old_id = store.insert(String::from("Dragon")).unwrap();
///
/// let dragon = store.remove(old_id).unwrap();
///
/// assert_eq!(dragon, "Dragon");
/// assert!(store.get(old_id).is_none());
///
/// let new_id = store.insert(dragon).unwrap();
///
/// assert_ne!(old_id, new_id);
/// ```
/// 
/// Owns runtime objects and manages their identities.
///
/// Each store maintains an independent identity
/// namespace for its object kind.
#[derive(Debug)]
pub struct Store<T> {
    allocator: IdAllocator<T>,
    objects: BTreeMap<RuntimeId<T>, T>,
}

//-----------------------------------------------------
// Store impl
//-----------------------------------------------------

impl<T> Store<T> {
    pub fn new() -> Self {
        Self {
            allocator: IdAllocator::new(),
            objects: BTreeMap::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.objects.len()
    }

    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }

    /// Inserts an object and allocates its runtime identity.
    ///
    /// Returns the allocated identity on success.
    ///
    /// If the identity space is exhausted, returns the
    /// original object without modifying the store.
    pub fn insert(
        &mut self,
        object: T,
    ) -> Result<RuntimeId<T>, T> {
        let Some(id) = self.allocator.allocate() else {
            return Err(object);
        };

        let previous = self.objects.insert(id, object);

        assert!(
            previous.is_none(),
            "runtime identity collision"
        );

        Ok(id)
    }

    /// Removes an object and returns its ownership.
    ///
    /// Returns None if the identity does not exist.
    ///
    /// Removed identities are never reused during the
    /// lifetime of this store.
    pub fn remove(&mut self, id: RuntimeId<T>) -> Option<T> {
        self.objects.remove(&id)
    }

}

//-----------------------------------------------------
// Store impl accessor
//-----------------------------------------------------

impl<T> Store<T> {
    /// Returns whether the given identity exists.
    pub fn contains(&self, id: RuntimeId<T>) -> bool {
        self.objects.contains_key(&id)
    }

    /// Returns an immutable reference to an object.
    pub fn get(&self, id: RuntimeId<T>) -> Option<&T> {
        self.objects.get(&id)
    }

    /// Returns a mutable reference to an object.
    pub fn get_mut(&mut self, id: RuntimeId<T>) -> Option<&mut T> {
        self.objects.get_mut(&id)
    }

    /// Iterates over objects in ascending identity order.
    pub fn iter(
        &self,
    ) -> impl Iterator<Item = (RuntimeId<T>, &T)> + '_ {
        self.objects
            .iter()
            .map(|(&id, object)| (id, object))
    }

    /// Mutably iterates over objects in ascending identity order.
    pub fn iter_mut(
        &mut self,
    ) -> impl Iterator<Item = (RuntimeId<T>, &mut T)> + '_ {
        self.objects
            .iter_mut()
            .map(|(&id, object)| (id, object))
    }
}

//-----------------------------------------------------
// Store Default
//-----------------------------------------------------

impl<T> Default for Store<T> {
    fn default() -> Self {
        Self::new()
    }
}

