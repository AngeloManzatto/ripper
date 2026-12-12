# RIPPER — ECS Development Roadmap

**Date:** 2026-12-12  
**Parent roadmap:** Phase 2 — Runtime architecture  
**Current milestone:** Phase 2.4 — Entity placement  
**Last reported regression:** 630 passed, 0 failed, 0 ignored, 0 measured, 17 filtered out, 0.16s.

This is a focused companion to `roadmap.md`, not a replacement for the overall development plan. It records the ECS architecture decision and expands Phase 2.4 into small, testable implementation steps. The independently added sound kind contributes to the current test baseline; its source has not yet been reviewed in this discussion.

## 1. Objective

Establish a small, typed, deterministic Entity Component System (ECS) suitable for a research-oriented roguelike engine. Support independent runtime entities with independently attachable components, controlled lifetimes, component queries and, eventually, systems that operate on capabilities rather than entity species.

The ECS must support headless experiments and controlled variation of agent capabilities without requiring an advanced external ECS framework or prematurely optimizing data layout.

## 2. Decisions already made

- [x] Phase 2.3: generic runtime identities, allocation, stores, authority IDs, namespaces, and exclusive namespace tokens.
- [x] 2.4.1 — Model B: the world owns runtime entities; levels describe physical environments.
- [x] 2.4.2.1 — Introduced `LevelId = RuntimeId<Level>`.
- [x] Adopt component-based state and an ECS architecture before rendering, collision and simulation depend on entity state.
- [x] Preserve the current identity/storage infrastructure; no rewrite of Phase 2.3 is required.
- [x] Separate generic ECS infrastructure from domain-specific components and systems.

**Current implementation state:** `Location` has not been created. No ECS storage or world integration has been implemented yet.

## 3. Architecture and dependency direction

```text
world (domain state, components, rules)
    |
    v
ecs (generic component infrastructure)
    |
    v
core (typed identity, namespaces, allocation, storage)
```

World may also use core and validated content definitions directly. ECS must not depend on world or content. Rendering consumes world state; the simulation does not depend on graphical or audio presentation.

Target module layout for the initial milestone (create only files needed by the current step):

```text
src/ripper/
├── core/
│   ├── namespace.rs
│   ├── runtime_id.rs
│   ├── store.rs
│   └── ...
├── ecs/
│   ├── mod.rs
│   ├── component_store.rs
│   └── tests/
│       ├── mod.rs
│       └── test_component_store.rs
└── world/
    ├── mod.rs
    ├── ids.rs
    ├── entity.rs
    ├── entity_store.rs
    ├── level.rs
    ├── level_store.rs
    ├── world.rs
    ├── components/
    │   ├── mod.rs
    │   ├── location.rs
    │   └── tests/
    │       ├── mod.rs
    │       └── test_location.rs
    └── tests/
```

Later, world-specific systems may live under `world/systems/` or the simulation module; generic query and scheduling machinery may live under `ecs/`. These future boundaries are not yet finalized.

## 4. Core contracts

| Concept | Responsibility |
|---|---|
| RuntimeId<T> | Stable, typed identity in a namespace. |
| NamespaceAuthority | Issue independent namespace ownership tokens. |
| Store<T> | Own independent objects and allocate runtime identities. |
| ComponentStore<E, C> | Associate at most one component C with an existing runtime identity of type E. Does not allocate identities. |
| Entity | Minimal runtime record associated with its definition. |
| EntityId | Stable identity of an entity, independent of its components and location. |
| LevelId | Identity of a runtime level. |
| Location | A level identity plus a Position; a data component, not a validator. |
| World | Own runtime stores and component collections and enforce cross-store invariants. |

The initial storage design is a typed, ordered map:

```rust
pub struct ComponentStore<E, C> {
    components: BTreeMap<RuntimeId<E>, C>,
}
```

This is a conceptual representation, not a finalized public API. The full runtime identity is the key; never key by the local integer alone. Core runtime object storage and component storage have different responsibilities.

- Each component type has its own typed collection.
- No marker trait or dynamic type registry is needed for the first implementation.
- A component does not automatically receive its own runtime identity.
- A generic component store cannot establish that its owner exists: the World validates membership, including rejecting foreign and stale owner IDs.
- World exposes controlled mutation operations; mutable access to individual backing stores must not bypass world invariants.
- An entity can possess only one instance of a given component type in the initial design. Multi-valued capability data can later be represented by an appropriate component containing a collection.
- Duplicate attachment and replacement semantics must be explicit; decide the exact return types at the relevant implementation step.
- No duplicated authoritative spatial state: migrate the current Position out of Entity into Location when the World placement API is introduced.
- Components can change without changing EntityId. Moving between levels in the same world must preserve identity.
- World operations must validate all recoverable preconditions before committing related state changes; failed operations must leave the world consistent.
- Do not use random authority UUIDs to determine simulation behavior, scheduling, or ordering across environments.
- Runtime IDs are not security capabilities; the namespace system is intended to prevent unintended identity aliasing.

## 5. Phase 2.4 — ECS foundation and entity placement

### 2.4.1 — World ownership architecture (complete)

- [x] World-level ownership of entities.
- [x] Levels represent terrain and spatial boundaries.
- [x] Identity is independent of location; no privileged player.

### 2.4.2 — Spatial component and typed component storage

- [x] **2.4.2.1 — LevelId**: introduce the typed level identity.
- [ ] **2.4.2.2 — Location component**: create `world/components/mod.rs`, `world/components/location.rs`, and focused tests. Register the module. Location holds LevelId and Position; it does not verify level existence or bounds. Leave the current Entity unchanged. Test accessors, equality, different levels, different positions.
- [ ] **2.4.2.3 — ComponentStore foundation**: create the `ecs` module and the generic `ComponentStore<E, C>`. Start with construction, emptiness and length. Use complete typed RuntimeId keys; no allocator, namespace token or world dependency.
  - [ ] 2.4.2.3.1 — Empty storage and basic construction.
  - [ ] 2.4.2.3.2 — Component attachment and lookup, including explicit duplicate/replacement behavior.
  - [ ] 2.4.2.3.3 — Mutable access, removal and ordered iteration.
  - [ ] 2.4.2.3.4 — Generic component isolation tests using different owners, namespaces and authorities, plus type-safety checks.

**Exit criterion:** A standalone, tested Location component and generic component storage that do not depend on the World implementation.

### 2.4.3 — Minimal runtime world structure

- [ ] 2.4.3.1 — Introduce `LevelStore = Store<Level>`; reuse the existing generic storage contract.
- [ ] 2.4.3.2 — Construct the minimal World with its own NamespaceAuthority, LevelStore, EntityStore and Location component store. Initialize independent namespaces for independent runtime stores. Keep component collections private.
- [ ] 2.4.3.3 — Add controlled level insertion and immutable lookup; test empty World, independent worlds and stable level identity.

World can initially contain multiple levels without implementing travel or a general level lifecycle. Do not expose a bare public entity insertion operation that bypasses spatial validation.

### 2.4.4 — Placement validation

- [ ] 2.4.4.1 — Define the coordinate anchoring convention; Position remains a zero-based row/column coordinate.
- [ ] 2.4.4.2 — Validate that a target LevelId belongs to an existing level of this world.
- [ ] 2.4.4.3 — Validate that an anchor position is within the target level.
- [ ] 2.4.4.4 — Define how a runtime entity's definition reference is checked against the active content registry. Decide the content ownership/access API at this step.

Anchor validity is distinct from multi-cell collision and overlap. Detailed footprint and physics rules remain Phase 2.6 unless a minimal prerequisite is discovered.

### 2.4.5 — Entity placement operations

- [ ] 2.4.5.1 — Migrate Entity to a minimal definition-associated record, removing its current Position field; update the direct Entity/EntityStore tests. Do not create a second authoritative location field.
- [ ] 2.4.5.2 — Implement a controlled World placement/spawn operation that validates inputs, creates an EntityId through EntityStore, and attaches Location. Handle recoverable failures without publishing partially placed entities.
- [ ] 2.4.5.3 — Test successful placement, multiple entities sharing a definition, invalid levels/positions/definitions, foreign IDs and failure consistency.

A raw entity record is not itself a placed world entity. At this milestone, every live entity spawned through the World placement API has exactly one Location. Later, deliberately unplaced entities and inventory membership may require other state models.

### 2.4.6 — Component-based spatial queries

- [ ] 2.4.6.1 — Retrieve an entity's Location by EntityId.
- [ ] 2.4.6.2 — Query the entities belonging to a particular level.
- [ ] 2.4.6.3 — Query entities anchored at a particular position.
- [ ] 2.4.6.4 — Test foreign/stale IDs, empty results, distinct levels with identical coordinates and deterministic iteration within a world.

Start with simple ordered scans; introduce spatial indexes only when needed. If an index is added, Location remains the authoritative state and index consistency must be enforced.

### 2.4.7 — Entity and component lifetime

- [ ] 2.4.7.1 — Define controlled removal of an entity and its attached components.
- [ ] 2.4.7.2 — Test removal, stale IDs, component cleanup, rejection of foreign IDs and preservation of unrelated entities.
- [ ] 2.4.7.3 — Define the policy for occupied level removal before making it available. No orphan Location component should remain.

### 2.4.8 — Integration and checkpoint

- [ ] Test a populated world with independent entities and multiple levels.
- [ ] Verify that components never refer to missing entities and that placed entities reference existing levels.
- [ ] Verify that identical local coordinates in different levels are distinguished.
- [ ] Verify rejection of invalid placement without partial changes.
- [ ] Run focused tests, full RIPPER regression, examples compilation and documentation tests.
- [ ] Update overall roadmap and changelog with the actual verified test baseline.

**Phase 2.4 exit criterion:** A headless World can own levels and entities, attach authoritative Location components, validate placement, query entities spatially and remove entities consistently. The ECS foundation is typed, deterministic and reusable. The world does not need a renderer or a scheduler to satisfy this criterion.

## 6. ECS growth through the remaining original roadmap

These are planned integration points, not implementation authorization for the current substep.

| Parent step | ECS role |
|---|---|
| 2.5 — Entity rendering | Read entity definition references and Location components; render only the selected level. |
| 2.6 — Spatial collision | Add independent collision and movement-related data as needed; validate terrain, footprints and overlap. |
| 2.7 — Actions | Represent intended interactions independently from entity state; use component capabilities to determine eligibility. |
| 2.8 — Events | Report resulting state changes and rejected attempts; keep events distinct from reward and observation. |
| 2.9 — Simulation state | Introduce explicit systems and deterministic execution order, simulation clock, and controlled state transitions. |
| 2.10 — Controllers | Assign human or autonomous decision-making independently of entity identity; introduce perception and memory when needed. |
| 2.11 — Game loop | Reuse the same simulation in graphical and headless modes; keep tick and frame timing separate. |

Start with explicit typed systems and queries. Formalize a generic system interface, query joins or scheduling abstraction only when actual usage demonstrates their need. A component is data; a system is behavior over eligible entities.

## 7. Research direction

ECS supports experiments where capabilities can be independently varied:

- Visual vs auditory vs multimodal perception.
- Memory present vs absent; controlled memory ablation.
- Movement and communication capabilities.
- Cooperative and competitive multi-agent behavior.
- Generative combinations of validated capabilities.
- Programmatic memory recording observations before and after attempted actions.

Component presence alone does not implement intelligence or guarantee emergent behavior. Systems, observation rules, learning mechanisms and experimental controls must be developed separately. Keep world state distinct from information accessible to a controller; do not assume that exposing internal entity IDs to an agent is appropriate.

## 8. Deliberately deferred

- Dynamic or type-erased component registration.
- Archetype-based or sparse-set optimized ECS storage; benchmark first.
- Generic query DSL, advanced schedulers, thread-parallel systems.
- External ECS framework integration.
- Serialization/restoration of runtime identities and components.
- Arbitrary runtime-generated Rust component types.
- Entity transfer between independent worlds, multi-level travel mechanics.
- Optional/unplaced entity membership, inventory and containment.
- Combat, metabolism, learning, artificial genetics and advanced research mechanisms.
- External graphical/audio asset management beyond separately agreed milestones.

## 9. Development methodology

1. Discuss one numbered step and its invariants.
2. Implement the smallest useful change, following the existing Rust section-banner convention.
3. Add focused tests in the relevant module.
4. Run focused tests and full `cargo test ripper::` regression; run `cargo check --tests --examples` and `cargo test --doc` for relevant public API changes.
5. Record actual results; do not mark a proposed step complete before it is verified.
6. Only then move to the next numbered step.

## Next step

**2.4.2.2 — Location component.** Place it under `world/components/` from the outset, with its tests under `world/components/tests/`. Do not change Entity, create ComponentStore, or introduce World in this step. The reported starting regression is 630 passing unit tests.

One small, tested step at a time.
