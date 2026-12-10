//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

//-----------------------------------------------------
// RuntimeId
//-----------------------------------------------------

///
/// Identities of different object kinds are incompatible.
///
/// ```compile_fail
/// use ripper::ripper::core::runtime_id::RuntimeId;
///
/// struct Entity;
/// struct Sound;
///
/// let entity_id = RuntimeId::<Entity>::new(42);
/// let sound_id = RuntimeId::<Sound>::new(42);
///
/// assert_eq!(entity_id, sound_id);
/// ```
/// 
/// A strongly typed identity for an individual
/// runtime object.
///
/// The type parameter distinguishes identities
/// belonging to different runtime object kinds.
pub struct RuntimeId<T> {
    value: u64,
    kind: PhantomData<fn() -> T>,
}

//-----------------------------------------------------
// RuntimeId impl
//-----------------------------------------------------

impl<T> RuntimeId<T> {
    pub const fn new(value: u64) -> Self {
        Self {
            value,
            kind: PhantomData,
        }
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
        self.value == other.value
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
        self.value.cmp(&other.value)
    }
}

//-----------------------------------------------------
// RuntimeId Debug
//-----------------------------------------------------

impl<T> fmt::Debug for RuntimeId<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("RuntimeId")
            .field(&self.value)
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
///
/// struct Entity;
///
/// let mut allocator = IdAllocator::<Entity>::new();
///
/// assert_eq!(
///     allocator.allocate(),
///     Some(RuntimeId::new(0))
/// );
///
/// assert_eq!(
///     allocator.allocate(),
///     Some(RuntimeId::new(1))
/// );
/// ```
/// 
/// Allocates sequential, strongly typed runtime identities.
///
/// Allocated identities are never reused during the
/// lifetime of this allocator.
pub struct IdAllocator<T> {
    next: Option<u64>,
    kind: PhantomData<fn() -> T>,
}

//-----------------------------------------------------
// IdAllocator impl
//-----------------------------------------------------

impl<T> IdAllocator<T> {
    pub const fn new() -> Self {
        Self {
            next: Some(0),
            kind: PhantomData,
        }
    }

    /// Allocates the next available runtime identity.
    ///
    /// Returns None if the identity space is exhausted.
    pub fn allocate(&mut self) -> Option<RuntimeId<T>> {
        let value = self.next?;

        self.next = value.checked_add(1);

        Some(RuntimeId::new(value))
    }
}

//-----------------------------------------------------
// IdAllocator Default
//-----------------------------------------------------

impl<T> Default for IdAllocator<T> {
    fn default() -> Self {
        Self::new()
    }
}

//-----------------------------------------------------
// IdAllocator Debug
//-----------------------------------------------------

impl<T> fmt::Debug for IdAllocator<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IdAllocator")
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

    struct TestObject;

    #[test]
    fn allocator_can_allocate_the_maximum_identity() {
        let mut allocator = IdAllocator::<TestObject> {
            next: Some(u64::MAX),
            kind: PhantomData,
        };

        assert_eq!(
            allocator.allocate(),
            Some(RuntimeId::new(u64::MAX))
        );
    }

    #[test]
    fn allocator_handles_exhaustion() {
        let mut allocator = IdAllocator::<TestObject> {
            next: Some(u64::MAX - 1),
            kind: PhantomData,
        };

        assert_eq!(
            allocator.allocate(),
            Some(RuntimeId::new(u64::MAX - 1))
        );

        assert_eq!(
            allocator.allocate(),
            Some(RuntimeId::new(u64::MAX))
        );

        assert_eq!(allocator.allocate(), None);
    }

    #[test]
    fn exhausted_allocator_remains_exhausted() {
        let mut allocator = IdAllocator::<TestObject> {
            next: None,
            kind: PhantomData,
        };

        for _ in 0..10 {
            assert_eq!(allocator.allocate(), None);
        }
    }
}