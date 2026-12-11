//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

use crate::ripper::core::namespace::{NamespaceId, NamespaceToken};

//-----------------------------------------------------
// RuntimeId
//-----------------------------------------------------

///
/// Identities of different object kinds are incompatible.
///
/// ```compile_fail,E0308
/// use ripper::ripper::core::runtime_id::RuntimeId;
/// use ripper::ripper::core::namespace::NamespaceAuthority;
///
/// struct Entity;
/// struct Sound;
///
/// let mut authority = NamespaceAuthority::new();
/// let namespace = authority.allocate().unwrap().id();
/// let entity_id = RuntimeId::<Entity>::new(namespace, 42);
/// let sound_id = RuntimeId::<Sound>::new(namespace, 42);
///
/// assert_eq!(entity_id, sound_id);
/// ```
///
/// A strongly typed identity for an individual
/// runtime object.
///
/// The type parameter distinguishes identities
/// belonging to different runtime object kinds.
/// The namespace distinguishes independent allocation domains.
pub struct RuntimeId<T> {
    namespace: NamespaceId,
    value: u64,
    kind: PhantomData<fn() -> T>,
}

//-----------------------------------------------------
// RuntimeId impl
//-----------------------------------------------------

impl<T> RuntimeId<T> {
    /// Constructs an identity value, not an allocation.
    pub const fn new(namespace: NamespaceId, value: u64) -> Self {
        Self {
            namespace,
            value,
            kind: PhantomData,
        }
    }

    pub const fn namespace(self) -> NamespaceId {
        self.namespace
    }

    pub const fn value(self) -> u64 {
        self.value
    }
}

//-----------------------------------------------------
// RuntimeId Clone
//-----------------------------------------------------

impl<T> Clone for RuntimeId<T> {
    fn clone(&self) -> Self {
        *self
    }
}

//-----------------------------------------------------
// RuntimeId Copy
//-----------------------------------------------------

impl<T> Copy for RuntimeId<T> {}

//-----------------------------------------------------
// RuntimeId PartialEq
//-----------------------------------------------------

impl<T> PartialEq for RuntimeId<T> {
    fn eq(&self, other: &Self) -> bool {
        self.namespace == other.namespace && self.value == other.value
    }
}

//-----------------------------------------------------
// RuntimeId Eq
//-----------------------------------------------------

impl<T> Eq for RuntimeId<T> {}

//-----------------------------------------------------
// RuntimeId Hash
//-----------------------------------------------------

impl<T> Hash for RuntimeId<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.namespace.hash(state);
        self.value.hash(state);
    }
}

//-----------------------------------------------------
// RuntimeId PartialOrd
//-----------------------------------------------------

impl<T> PartialOrd for RuntimeId<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

//-----------------------------------------------------
// RuntimeId Ord
//-----------------------------------------------------

impl<T> Ord for RuntimeId<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.namespace
            .cmp(&other.namespace)
            .then_with(|| self.value.cmp(&other.value))
    }
}

//-----------------------------------------------------
// RuntimeId Debug
//-----------------------------------------------------

impl<T> fmt::Debug for RuntimeId<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RuntimeId")
            .field("namespace", &self.namespace)
            .field("value", &self.value)
            .finish()
    }
}

//-----------------------------------------------------
// IdAllocator
//-----------------------------------------------------

///
/// # Examples
///
/// ```
/// use ripper::ripper::core::runtime_id::{
///     RuntimeId,
///     IdAllocator,
/// };
/// use ripper::ripper::core::namespace::NamespaceAuthority;
///
/// struct Entity;
///
/// let mut authority = NamespaceAuthority::new();
/// let token = authority.allocate().unwrap();
/// let namespace = token.id();
/// let mut allocator = IdAllocator::<Entity>::new(token);
///
/// assert_eq!(
///     allocator.allocate(),
///     Some(RuntimeId::new(namespace, 0))
/// );
///
/// assert_eq!(
///     allocator.allocate(),
///     Some(RuntimeId::new(namespace, 1))
/// );
/// ```
///
/// A token can initialize only one allocator.
///
/// ```compile_fail,E0382
/// use ripper::ripper::core::namespace::NamespaceAuthority;
/// use ripper::ripper::core::runtime_id::IdAllocator;
///
/// let mut authority = NamespaceAuthority::new();
/// let token = authority.allocate().unwrap();
/// let _a = IdAllocator::<String>::new(token);
/// let _b = IdAllocator::<String>::new(token);
/// ```
///
/// Allocates sequential, strongly typed runtime identities.
///
/// Allocated identities are never reused during the
/// lifetime of this allocator.
pub struct IdAllocator<T> {
    namespace: NamespaceId,
    next: Option<u64>,
    kind: PhantomData<fn() -> T>,
}

//-----------------------------------------------------
// IdAllocator impl
//-----------------------------------------------------

impl<T> IdAllocator<T> {
    pub fn new(token: NamespaceToken) -> Self {
        Self {
            namespace: token.id(),
            next: Some(0),
            kind: PhantomData,
        }
    }

    pub const fn namespace(&self) -> NamespaceId {
        self.namespace
    }

    /// Allocates the next available runtime identity.
    ///
    /// Returns None if the identity space is exhausted.
    pub fn allocate(&mut self) -> Option<RuntimeId<T>> {
        let value = self.next?;

        self.next = value.checked_add(1);

        Some(RuntimeId::new(self.namespace, value))
    }

    /// Creates an allocator with a specific allocation state.
    ///
    /// Available only during unit testing.
    #[cfg(test)]
    pub(crate) fn with_next(token: NamespaceToken, next: Option<u64>) -> Self {
        Self {
            namespace: token.id(),
            next,
            kind: PhantomData,
        }
    }
}

//-----------------------------------------------------
// IdAllocator Debug
//-----------------------------------------------------

impl<T> fmt::Debug for IdAllocator<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IdAllocator")
            .field("namespace", &self.namespace)
            .field("next", &self.next)
            .finish()
    }
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ripper::core::namespace::NamespaceAuthority;

    struct TestObject;

    #[test]
    fn allocator_can_allocate_the_maximum_identity() {
        let mut authority = NamespaceAuthority::new();
        let token = authority.allocate().unwrap();
        let mut allocator = IdAllocator::<TestObject>::with_next(token, Some(u64::MAX));

        assert_eq!(
            allocator.allocate(),
            Some(RuntimeId::new(allocator.namespace(), u64::MAX))
        );
    }

    #[test]
    fn allocator_handles_exhaustion() {
        let mut authority = NamespaceAuthority::new();
        let token = authority.allocate().unwrap();
        let mut allocator = IdAllocator::<TestObject>::with_next(token, Some(u64::MAX - 1));

        assert_eq!(
            allocator.allocate(),
            Some(RuntimeId::new(allocator.namespace(), u64::MAX - 1))
        );

        assert_eq!(
            allocator.allocate(),
            Some(RuntimeId::new(allocator.namespace(), u64::MAX))
        );

        assert_eq!(allocator.allocate(), None);
    }

    #[test]
    fn exhausted_allocator_remains_exhausted() {
        let mut authority = NamespaceAuthority::new();
        let token = authority.allocate().unwrap();
        let mut allocator = IdAllocator::<TestObject>::with_next(token, None);

        for _ in 0..10 {
            assert_eq!(allocator.allocate(), None);
        }
    }
}
