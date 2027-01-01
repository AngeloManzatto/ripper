# RIPPER — Identity: a practical guide

*Playground reference | 28 December 2026*

This guide covers the identity system only. It does not require a registry,
World, ECS, simulation or renderer. Each runnable example can replace the
contents of `inspect_identity.rs` independently.

## 1. The mental model

```text
NamespaceAuthority (UUID)
    |
    +-- allocate() --> NamespaceToken (namespace 0)
    |                      |
    |                      +-- IdAllocator<Entity>
    |                              +-- RuntimeId<Entity> (local 0)
    |                              +-- RuntimeId<Entity> (local 1)
    |
    +-- allocate() --> NamespaceToken (namespace 1)
                           |
                           +-- IdAllocator<Entity>
                                   +-- RuntimeId<Entity> (local 0)
```

**An authority allocates namespaces. An allocator allocates runtime IDs.**

| Type | What it represents | How to obtain it |
|---|---|---|
| `AuthorityId` | UUID of an authority | `authority.id()` |
| `NamespaceAuthority` | Manager of namespace allocation | `NamespaceAuthority::new()` |
| `NamespaceId` | Authority ID + local namespace number | `token.id()` |
| `NamespaceToken` | Exclusive ownership of an allocated namespace | `authority.allocate()` |
| `IdAllocator<T>` | Sequential allocator for runtime IDs of type T | `IdAllocator::<T>::new(token)` |
| `RuntimeId<T>` | Namespace ID + local object number, strongly typed | `allocator.allocate()` |

A UUID identifies an authority. A namespace number is not a UUID.
A namespace is identified by **both** its authority and its local number.

## 2. Create an authority and inspect a namespace

```rust
use ripper::ripper::core::namespace::NamespaceAuthority;

fn main() {
    let mut authority = NamespaceAuthority::new();

    let token = authority.allocate().unwrap();
    let namespace = token.id();

    println!("Authority UUID: {}", authority.id().value());
    println!("Namespace number: {}", namespace.value());
    println!("Complete namespace: {:?}", namespace);

    assert_eq!(namespace.authority(), authority.id());
    assert_eq!(namespace.value(), 0);
}
```

- `new()` generates a fresh authority UUID (version 4).
- `allocate()` reserves the next namespace number and returns its token.
- `token.id()` borrows the token and returns a copy of its ID.
- Both `AuthorityId` and `NamespaceId` implement `Copy`. The token does not.

The UUID changes between independent authorities. Its uniqueness is
probabilistic, not a mathematical guarantee.

## 3. Create an allocator and allocate three entity IDs

```rust
use ripper::ripper::core::namespace::NamespaceAuthority;
use ripper::ripper::core::runtime_id::IdAllocator;
use ripper::ripper::world::entity::Entity;

fn main() {
    let mut authority = NamespaceAuthority::new();
    let token = authority.allocate().unwrap();

    // Save the namespace identity before moving the token.
    let namespace = token.id();

    let mut allocator = IdAllocator::<Entity>::new(token);

    let a = allocator.allocate().unwrap();
    let b = allocator.allocate().unwrap();
    let c = allocator.allocate().unwrap();

    assert_eq!(a.value(), 0);
    assert_eq!(b.value(), 1);
    assert_eq!(c.value(), 2);

    assert_eq!(a.namespace(), namespace);
    assert_eq!(b.namespace(), namespace);
    assert_eq!(c.namespace(), namespace);

    assert_ne!(a, b);
    assert_ne!(a, c);
    assert_ne!(b, c);

    println!("{:?}", a);
    println!("{:?}", b);
    println!("{:?}", c);
}
```

We created **one allocator and three IDs**, not three allocators.

The type parameter `Entity` determines which runtime object kind the IDs
represent. It is a type, not an entity instance passed into the constructor.

Allocating IDs does not instantiate, store or spawn entities. It only
issues their identities.

## 4. Two allocators in the same authority

```rust
use ripper::ripper::core::namespace::NamespaceAuthority;
use ripper::ripper::core::runtime_id::IdAllocator;
use ripper::ripper::world::entity::Entity;

fn main() {
    let mut authority = NamespaceAuthority::new();

    let token_a = authority.allocate().unwrap();
    let token_b = authority.allocate().unwrap();

    let mut allocator_a = IdAllocator::<Entity>::new(token_a);
    let mut allocator_b = IdAllocator::<Entity>::new(token_b);

    let a = allocator_a.allocate().unwrap();
    let b = allocator_b.allocate().unwrap();

    assert_eq!(a.value(), b.value());
    assert_eq!(a.namespace().authority(), b.namespace().authority());

    assert_eq!(a.namespace().value(), 0);
    assert_eq!(b.namespace().value(), 1);
    assert_ne!(a.namespace(), b.namespace());
    assert_ne!(a, b);
}
```

| ID | Authority | Namespace number | Runtime number |
|---|---|---:|---:|
| a | A | 0 | 0 |
| b | A | 1 | 0 |

Same authority, same runtime number, different namespaces: different IDs.

## 5. Two independent authorities

```rust
use ripper::ripper::core::namespace::NamespaceAuthority;
use ripper::ripper::core::runtime_id::IdAllocator;
use ripper::ripper::world::entity::Entity;

fn main() {
    let mut authority_a = NamespaceAuthority::new();
    let mut authority_b = NamespaceAuthority::new();

    let mut allocator_a = IdAllocator::<Entity>::new(
        authority_a.allocate().unwrap(),
    );
    let mut allocator_b = IdAllocator::<Entity>::new(
        authority_b.allocate().unwrap(),
    );

    let a = allocator_a.allocate().unwrap();
    let b = allocator_b.allocate().unwrap();

    assert_eq!(a.value(), b.value());
    assert_eq!(a.namespace().value(), b.namespace().value());

    assert_ne!(a.namespace().authority(), b.namespace().authority());
    assert_ne!(a.namespace(), b.namespace());
    assert_ne!(a, b);
}
```

| ID | Authority | Namespace number | Runtime number |
|---|---|---:|---:|
| a | A | 0 | 0 |
| b | B | 0 | 0 |

Same namespace number and runtime number, different authority UUIDs.
With independently generated UUIDs, we expect distinct complete IDs.

For IDs of the same type, compare the complete identities with `==`,
not just their `value()`. The type parameter also prevents mixing kinds.

## 6. Ownership: why a token cannot be reused

**This example is intentionally invalid and must not compile.**

```compile_fail
use ripper::ripper::core::namespace::NamespaceAuthority;
use ripper::ripper::core::runtime_id::IdAllocator;
use ripper::ripper::world::entity::Entity;

fn main() {
    let mut authority = NamespaceAuthority::new();
    let token = authority.allocate().unwrap();

    let _allocator_a = IdAllocator::<Entity>::new(token);
    let _allocator_b = IdAllocator::<Entity>::new(token);
}
```

Expected error: use of moved value (`E0382`).

The first constructor takes ownership of the token. The token cannot be
copied or cloned, and its private field prevents external code from
constructing one manually.

Knowing a `NamespaceId` is not equivalent to possessing a
`NamespaceToken`.

If a token is dropped without creating an allocator, its namespace is
not returned to the authority for reuse. Save the token itself if you
intend to initialize an allocator later.

The public identity constructors (e.g. `NamespaceId::new` and
`RuntimeId::<Entity>::new`) construct values. They do not allocate,
reserve or validate an object's existence. Do not substitute them for
the allocation API when issuing new runtime identities.

## 7. Definition IDs are a separate concept

```rust
use ripper::ripper::content::ids::{EntityDefId, TerrainDefId};

fn main() {
    let entity_def = EntityDefId::new(0);
    let terrain_def = TerrainDefId::new(0);

    println!("{:?}", entity_def);
    println!("{:?}", terrain_def);

    // Uncomment to see a type mismatch:
    // let wrong: TerrainDefId = entity_def;
}
```

A definition ID refers to a content definition, such as the goblin
template. A runtime ID refers to an individual runtime object.

A thousand goblins can share the same definition but each must receive
its own runtime identity. Manually constructing a definition ID does
not establish that the definition actually exists in a registry.

## Quick reference

| I want to... | Use |
|---|---|
| Start a new independent authority | `NamespaceAuthority::new()` |
| Reserve a new namespace | `authority.allocate()` |
| Inspect the authority UUID | `authority.id().value()` |
| Inspect a namespace without moving its token | `token.id()` |
| Start issuing entity IDs | `IdAllocator::<Entity>::new(token)` |
| Allocate another ID | `allocator.allocate()` |
| Inspect an ID's local number | `id.value()` |
| Inspect its namespace number | `id.namespace().value()` |
| Inspect its authority UUID | `id.namespace().authority().value()` |
| Check identity equality | `a == b` (same ID type) |

Both allocation methods return `Option` because the counters are
finite and cannot wrap around. Using `unwrap()` is convenient for a
small playground experiment. Production code must decide how to
handle exhaustion (`None`) rather than panic.

Counters do not reuse issued numbers during the lifetime of their
respective authority or allocator. The normal token-based constructor
prevents accidental duplication of an allocator for a namespace.

## Learning workflow

- Run a single example at a time and inspect its variables in VS Code.
- Change one piece of the example, predict the result, and run it again.
- Read the live API documentation: `cargo doc --open` from RIPPER's crate root.
- Check Rust documentation examples with `cargo test --doc`.
- Leave intentionally non-compiling code commented out in runnable playground files.

**One authority. One token per allocated namespace. One allocator per
token. Many runtime identities per allocator.**

Examples follow the namespace implementation and namespace-aware
allocator API shared in the playground discussion. They are reference
examples, not changes to engine code.
