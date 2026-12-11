//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use uuid::Uuid;

//-----------------------------------------------------
// AuthorityId
//-----------------------------------------------------

///
/// # Examples
///
/// ```
/// use ripper::ripper::core::namespace::AuthorityId;
///
/// let original = AuthorityId::generate();
///
/// let restored = AuthorityId::from_uuid(
///     original.value()
/// );
///
/// assert_eq!(original, restored);
/// assert_eq!(original.value().get_version_num(), 4);
/// ```
/// 
/// Identifies an independent runtime identity authority.
///
/// Newly generated identities use UUID version 4,
/// providing probabilistic uniqueness across processes
/// and independent simulation executions.
///
/// An authority identity is independent of simulation
/// seeds, spatial locations and object kinds.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
)]
pub struct AuthorityId {
    value: Uuid,
}

//-----------------------------------------------------
// AuthorityId impl
//-----------------------------------------------------

impl AuthorityId {
    /// Generates a new authority identity.
    pub fn generate() -> Self {
        Self {
            value: Uuid::new_v4(),
        }
    }

    /// Constructs an identity from an existing UUID.
    pub const fn from_uuid(value: Uuid) -> Self {
        Self { value }
    }

    /// Returns the underlying UUID.
    pub const fn value(self) -> Uuid {
        self.value
    }
}

//-----------------------------------------------------
// NamespaceId
//-----------------------------------------------------

///
/// # Examples
///
/// ```
/// use ripper::ripper::core::namespace::{
///     AuthorityId,
///     NamespaceId,
/// };
///
/// let authority = AuthorityId::generate();
///
/// let a = NamespaceId::new(authority, 0);
/// let b = NamespaceId::new(authority, 1);
///
/// assert_ne!(a, b);
/// assert_eq!(a.authority(), b.authority());
/// assert_eq!(a.value(), 0);
/// ```
/// 
/// Identifies a runtime identity namespace.
///
/// A namespace is identified by its originating
/// authority and a local namespace number.
///
/// Namespace identity is independent of spatial
/// location and runtime object kind.
///
/// Possessing a NamespaceId does not grant ownership
/// of the namespace or permission to allocate objects
/// within it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NamespaceId {
    authority: AuthorityId,
    value: u64,
}

//-----------------------------------------------------
// NamespaceId impl
//-----------------------------------------------------

impl NamespaceId {
    /// Constructs a namespace identity.
    pub const fn new(
        authority: AuthorityId,
        value: u64,
    ) -> Self {
        Self {
            authority,
            value,
        }
    }

    /// Returns the originating authority identity.
    pub const fn authority(self) -> AuthorityId {
        self.authority
    }

    /// Returns the local namespace number.
    pub const fn value(self) -> u64 {
        self.value
    }
}

//-----------------------------------------------------
// NamespaceToken
//-----------------------------------------------------

/// Represents exclusive ownership of an allocated
/// runtime identity namespace.
///
/// Tokens can only be issued by a NamespaceAuthority.
/// They cannot be copied or cloned.
#[derive(Debug)]
pub struct NamespaceToken {
    id: NamespaceId,
}

//-----------------------------------------------------
// NamespaceToken impl
//-----------------------------------------------------

impl NamespaceToken {
    /// Returns the identity of the owned namespace.
    pub const fn id(&self) -> NamespaceId {
        self.id
    }
}

//-----------------------------------------------------
// NamespaceAuthority
//-----------------------------------------------------

///
/// ```compile_fail
/// use ripper::ripper::core::namespace::NamespaceAuthority;
///
/// let mut authority = NamespaceAuthority::new();
/// let token = authority.allocate().unwrap();
///
/// let duplicate = token.clone();
/// ```
///
/// ```compile_fail
/// use ripper::ripper::core::namespace::NamespaceAuthority;
///
/// let mut authority = NamespaceAuthority::new();
/// let token = authority.allocate().unwrap();
///
/// let moved = token;
///
/// assert_eq!(token.id(), moved.id());
/// ```
/// 
///
/// ```compile_fail
/// use ripper::ripper::core::namespace::{
///     AuthorityId,
///     NamespaceId,
///     NamespaceToken,
/// };
///
/// let id = NamespaceId::new(
///     AuthorityId::generate(),
///     0,
/// );
///
/// let token = NamespaceToken { id };
/// ```
///
/// ```compile_fail
/// use ripper::ripper::core::namespace::NamespaceAuthority;
///
/// let authority = NamespaceAuthority::new();
/// let duplicate = authority.clone();
/// ```
/// Owns the allocation of runtime identity namespaces.
///
/// Each authority receives an independently generated
/// authority identity.
///
/// Namespace numbers are allocated sequentially and
/// are never reused during the authority's lifetime.
#[derive(Debug)]
pub struct NamespaceAuthority {
    id: AuthorityId,
    next: Option<u64>,
}

//-----------------------------------------------------
// NamespaceAuthority impl
//-----------------------------------------------------

impl NamespaceAuthority {
    /// Creates an independent namespace authority.
    pub fn new() -> Self {
        Self {
            id: AuthorityId::generate(),
            next: Some(0),
        }
    }

    /// Returns the authority identity.
    pub const fn id(&self) -> AuthorityId {
        self.id
    }

    /// Allocates ownership of a new namespace.
    ///
    /// Returns None when the namespace number space
    /// has been exhausted.
    pub fn allocate(&mut self) -> Option<NamespaceToken> {
        let value = self.next?;

        self.next = value.checked_add(1);

        Some(NamespaceToken {
            id: NamespaceId::new(self.id, value),
        })
    }
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authority_allocates_maximum_namespace_value() {
        let mut authority = NamespaceAuthority {
            id: AuthorityId::generate(),
            next: Some(u64::MAX),
        };

        let token = authority.allocate().unwrap();

        assert_eq!(token.id().value(), u64::MAX);
        assert!(authority.allocate().is_none());
    }

    #[test]
    fn authority_allocates_final_two_namespaces() {
        let mut authority = NamespaceAuthority {
            id: AuthorityId::generate(),
            next: Some(u64::MAX - 1),
        };

        let a = authority.allocate().unwrap();
        let b = authority.allocate().unwrap();

        assert_eq!(a.id().value(), u64::MAX - 1);
        assert_eq!(b.id().value(), u64::MAX);

        assert!(authority.allocate().is_none());
    }

    #[test]
    fn exhausted_authority_remains_exhausted() {
        let mut authority = NamespaceAuthority {
            id: AuthorityId::generate(),
            next: None,
        };

        for _ in 0..100 {
            assert!(authority.allocate().is_none());
        }
    }
}