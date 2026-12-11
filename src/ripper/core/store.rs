//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeMap;

use crate::ripper::core::namespace::{NamespaceId, NamespaceToken};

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
/// use ripper::ripper::core::namespace::NamespaceAuthority;
///
/// let mut authority = NamespaceAuthority::new();
/// let mut store = Store::<String>::new(authority.allocate().unwrap());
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
/// namespace for its object kind. Foreign identities never
/// resolve to local objects.
///
/// ```compile_fail,E0382
/// use ripper::ripper::core::namespace::NamespaceAuthority;
/// use ripper::ripper::core::store::Store;
///
/// let mut authority = NamespaceAuthority::new();
/// let token = authority.allocate().unwrap();
/// let _a = Store::<String>::new(token);
/// let _b = Store::<String>::new(token);
/// ```
#[derive(Debug)]
pub struct Store<T> {
    allocator: IdAllocator<T>,
    objects: BTreeMap<RuntimeId<T>, T>,
}

//-----------------------------------------------------
// Store impl
//-----------------------------------------------------

impl<T> Store<T> {
    pub fn new(token: NamespaceToken) -> Self {
        Self {
            allocator: IdAllocator::new(token),
            objects: BTreeMap::new(),
        }
    }

    pub const fn namespace(&self) -> NamespaceId {
        self.allocator.namespace()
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
    /// Returns None if the identity does not exist or is foreign.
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
// Tests
//-----------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ripper::core::namespace::NamespaceAuthority;

    fn namespace_token() -> NamespaceToken {
        NamespaceAuthority::new().allocate().unwrap()
    }

    #[test]
    fn exhausted_store_returns_original_object() {
        let mut store = Store::<String> {
            allocator: IdAllocator::with_next(namespace_token(), None),
            objects: BTreeMap::new(),
        };

        let object = String::from("Dragon");

        let result = store.insert(object);

        assert_eq!(
            result,
            Err(String::from("Dragon"))
        );

        assert!(store.is_empty());
    }

    #[test]
    fn store_can_allocate_maximum_identity() {
        let mut store = Store::<String> {
            allocator: IdAllocator::with_next(
                namespace_token(),
                Some(u64::MAX)
            ),
            objects: BTreeMap::new(),
        };

        let id = store
            .insert(String::from("Dragon"))
            .unwrap();

        assert_eq!(id.value(), u64::MAX);
        assert_eq!(store.len(), 1);
        assert_eq!(store.get(id).unwrap(), "Dragon");
    }

    #[test]
    fn failed_insertion_preserves_existing_objects() {
        let mut store = Store::<String> {
            allocator: IdAllocator::with_next(
                namespace_token(),
                Some(u64::MAX)
            ),
            objects: BTreeMap::new(),
        };

        let id = store
            .insert(String::from("Dragon"))
            .unwrap();

        let result = store.insert(
            String::from("Goblin")
        );

        assert_eq!(
            result,
            Err(String::from("Goblin"))
        );

        assert_eq!(store.len(), 1);
        assert_eq!(store.get(id).unwrap(), "Dragon");
    }

    #[test]
    fn exhausted_store_remains_exhausted() {
        let mut store = Store::<String> {
            allocator: IdAllocator::with_next(namespace_token(), None),
            objects: BTreeMap::new(),
        };

        for _ in 0..100 {
            assert!(
                store.insert(String::from("Goblin"))
                    .is_err()
            );
        }

        assert!(store.is_empty());
    }

    #[test]
    fn removal_does_not_restore_exhausted_identity_space() {
        let mut store = Store::<String> {
            allocator: IdAllocator::with_next(
                namespace_token(),
                Some(u64::MAX)
            ),
            objects: BTreeMap::new(),
        };

        let id = store
            .insert(String::from("Dragon"))
            .unwrap();

        let dragon = store.remove(id).unwrap();

        assert!(store.is_empty());

        assert_eq!(
            store.insert(dragon),
            Err(String::from("Dragon"))
        );

        assert!(store.is_empty());
        assert!(!store.contains(id));
    }
}
