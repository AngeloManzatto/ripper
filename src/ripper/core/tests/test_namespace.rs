//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::{BTreeSet, HashSet};

use uuid::Uuid;

use crate::ripper::core::namespace::{
    AuthorityId,
    NamespaceId,
    NamespaceAuthority,
};

//-----------------------------------------------------
// AuthorityId
//-----------------------------------------------------

#[test]
fn authority_id_preserves_uuid() {
    let value = Uuid::from_u128(42);

    let id = AuthorityId::from_uuid(value);

    assert_eq!(id.value(), value);
}

#[test]
fn authority_id_equality() {
    let a = AuthorityId::from_uuid(
        Uuid::from_u128(42)
    );

    let b = AuthorityId::from_uuid(
        Uuid::from_u128(42)
    );

    assert_eq!(a, b);
}

#[test]
fn authority_id_inequality() {
    let a = AuthorityId::from_uuid(
        Uuid::from_u128(42)
    );

    let b = AuthorityId::from_uuid(
        Uuid::from_u128(43)
    );

    assert_ne!(a, b);
}

#[test]
fn authority_id_is_copyable() {
    let a = AuthorityId::from_uuid(
        Uuid::from_u128(42)
    );

    let b = a;

    assert_eq!(a, b);
}

#[test]
fn authority_id_supports_hashing() {
    let a = AuthorityId::from_uuid(
        Uuid::from_u128(42)
    );

    let b = AuthorityId::from_uuid(
        Uuid::from_u128(43)
    );

    let mut ids = HashSet::new();

    assert!(ids.insert(a));
    assert!(!ids.insert(a));
    assert!(ids.insert(b));

    assert_eq!(ids.len(), 2);
}

#[test]
fn authority_id_supports_ordering() {
    let a = AuthorityId::from_uuid(
        Uuid::from_u128(1)
    );

    let b = AuthorityId::from_uuid(
        Uuid::from_u128(2)
    );

    let c = AuthorityId::from_uuid(
        Uuid::from_u128(3)
    );

    let ids = BTreeSet::from([c, a, b]);

    let actual: Vec<_> = ids.into_iter().collect();

    assert_eq!(actual, vec![a, b, c]);
}

#[test]
fn generated_authority_id_is_uuid_v4() {
    let id = AuthorityId::generate();

    assert_eq!(id.value().get_version_num(), 4);
}

#[test]
fn generated_authority_id_is_not_nil() {
    let id = AuthorityId::generate();

    assert!(!id.value().is_nil());
}

#[test]
fn independently_generated_authority_ids_are_distinct() {
    let a = AuthorityId::generate();
    let b = AuthorityId::generate();

    assert_ne!(a, b);
}

#[test]
fn generated_authority_ids_have_no_observed_collisions() {
    let mut ids = HashSet::new();

    for _ in 0..10_000 {
        assert!(ids.insert(AuthorityId::generate()));
    }

    assert_eq!(ids.len(), 10_000);
}

#[test]
fn authority_id_supports_uuid_round_trip() {
    let original = AuthorityId::generate();

    let restored = AuthorityId::from_uuid(
        original.value()
    );

    assert_eq!(original, restored);
}

#[test]
fn authority_id_occupies_sixteen_bytes() {
    assert_eq!(
        std::mem::size_of::<AuthorityId>(),
        16
    );
}

//-----------------------------------------------------
// NamespaceId
//-----------------------------------------------------

#[test]
fn namespace_id_preserves_authority() {
    let authority = AuthorityId::generate();
    let id = NamespaceId::new(authority, 42);

    assert_eq!(id.authority(), authority);
}

#[test]
fn namespace_id_preserves_value() {
    let authority = AuthorityId::generate();
    let id = NamespaceId::new(authority, 42);

    assert_eq!(id.value(), 42);
}

#[test]
fn namespace_id_equality() {
    let authority = AuthorityId::generate();

    let a = NamespaceId::new(authority, 42);
    let b = NamespaceId::new(authority, 42);

    assert_eq!(a, b);
}

#[test]
fn namespace_ids_with_different_values_are_distinct() {
    let authority = AuthorityId::generate();

    let a = NamespaceId::new(authority, 0);
    let b = NamespaceId::new(authority, 1);

    assert_ne!(a, b);
}

#[test]
fn namespace_ids_with_different_authorities_are_distinct() {
    let authority_a =
        AuthorityId::from_uuid(Uuid::from_u128(1));

    let authority_b =
        AuthorityId::from_uuid(Uuid::from_u128(2));

    let a = NamespaceId::new(authority_a, 0);
    let b = NamespaceId::new(authority_b, 0);

    assert_ne!(a, b);
}

#[test]
fn namespace_id_is_copyable() {
    let authority = AuthorityId::generate();

    let a = NamespaceId::new(authority, 42);
    let b = a;

    assert_eq!(a, b);
}

#[test]
fn namespace_id_supports_hashing() {
    let authority_a =
        AuthorityId::from_uuid(Uuid::from_u128(1));

    let authority_b =
        AuthorityId::from_uuid(Uuid::from_u128(2));

    let a = NamespaceId::new(authority_a, 0);
    let b = NamespaceId::new(authority_a, 1);
    let c = NamespaceId::new(authority_b, 0);

    let mut ids = HashSet::new();

    assert!(ids.insert(a));
    assert!(!ids.insert(a));
    assert!(ids.insert(b));
    assert!(ids.insert(c));

    assert_eq!(ids.len(), 3);
}

#[test]
fn namespace_id_orders_local_values() {
    let authority = AuthorityId::generate();

    let a = NamespaceId::new(authority, 0);
    let b = NamespaceId::new(authority, 1);
    let c = NamespaceId::new(authority, 2);

    let ids = BTreeSet::from([c, a, b]);

    let actual: Vec<_> = ids.into_iter().collect();

    assert_eq!(actual, vec![a, b, c]);
}

#[test]
fn namespace_id_orders_authorities_first() {
    let authority_a =
        AuthorityId::from_uuid(Uuid::from_u128(1));

    let authority_b =
        AuthorityId::from_uuid(Uuid::from_u128(2));

    let a = NamespaceId::new(authority_a, 0);
    let b = NamespaceId::new(authority_a, 1);
    let c = NamespaceId::new(authority_b, 0);
    let d = NamespaceId::new(authority_b, 1);

    let ids = BTreeSet::from([d, b, c, a]);

    let actual: Vec<_> = ids.into_iter().collect();

    assert_eq!(actual, vec![a, b, c, d]);
}

#[test]
fn namespace_id_accepts_zero() {
    let authority = AuthorityId::generate();
    let id = NamespaceId::new(authority, 0);

    assert_eq!(id.value(), 0);
}

#[test]
fn namespace_id_accepts_maximum_value() {
    let authority = AuthorityId::generate();
    let id = NamespaceId::new(authority, u64::MAX);

    assert_eq!(id.value(), u64::MAX);
}

#[test]
fn namespace_id_supports_round_trip() {
    let authority = AuthorityId::generate();
    let original = NamespaceId::new(authority, 42);

    let restored = NamespaceId::new(
        original.authority(),
        original.value(),
    );

    assert_eq!(original, restored);
}

//-----------------------------------------------------
// NamespaceAuthority
//-----------------------------------------------------

#[test]
fn namespace_authority_has_valid_identity() {
    let authority = NamespaceAuthority::new();

    assert_eq!(
        authority.id().value().get_version_num(),
        4
    );
}

#[test]
fn independent_authorities_have_distinct_identities() {
    let a = NamespaceAuthority::new();
    let b = NamespaceAuthority::new();

    assert_ne!(a.id(), b.id());
}

#[test]
fn namespace_allocation_starts_at_zero() {
    let mut authority = NamespaceAuthority::new();
    let token = authority.allocate().unwrap();

    assert_eq!(token.id().value(), 0);
}

#[test]
fn namespace_allocation_is_sequential() {
    let mut authority = NamespaceAuthority::new();

    for expected in 0..100 {
        let token = authority.allocate().unwrap();

        assert_eq!(token.id().value(), expected);
    }
}

#[test]
fn allocated_namespace_preserves_authority() {
    let mut authority = NamespaceAuthority::new();
    let token = authority.allocate().unwrap();

    assert_eq!(
        token.id().authority(),
        authority.id()
    );
}

#[test]
fn allocated_namespaces_are_unique() {
    let mut authority = NamespaceAuthority::new();
    let mut ids = HashSet::new();

    for _ in 0..10_000 {
        let token = authority.allocate().unwrap();

        assert!(ids.insert(token.id()));
    }

    assert_eq!(ids.len(), 10_000);
}

#[test]
fn independent_authorities_allocate_distinct_namespaces() {
    let mut a = NamespaceAuthority::new();
    let mut b = NamespaceAuthority::new();

    let token_a = a.allocate().unwrap();
    let token_b = b.allocate().unwrap();

    assert_eq!(token_a.id().value(), 0);
    assert_eq!(token_b.id().value(), 0);

    assert_ne!(token_a.id(), token_b.id());
}

#[test]
fn dropped_namespace_is_not_reused() {
    let mut authority = NamespaceAuthority::new();

    let first_id = {
        let token = authority.allocate().unwrap();
        token.id()
    };

    let second = authority.allocate().unwrap();

    assert_ne!(first_id, second.id());
    assert_eq!(second.id().value(), 1);
}

#[test]
fn namespace_token_preserves_identity() {
    let mut authority = NamespaceAuthority::new();
    let token = authority.allocate().unwrap();

    let a = token.id();
    let b = token.id();

    assert_eq!(a, b);
}

#[test]
fn namespace_allocation_does_not_change_authority_identity() {
    let mut authority = NamespaceAuthority::new();
    let original = authority.id();

    for _ in 0..100 {
        authority.allocate().unwrap();
    }

    assert_eq!(authority.id(), original);
}