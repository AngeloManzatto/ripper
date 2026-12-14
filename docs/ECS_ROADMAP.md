# RIPPER — ECS Development Roadmap

**Created:** 2026-12-12  
**Last updated:** 2026-12-14  
**Parent roadmap:** Phase 2 — Runtime architecture  
**Status:** Phase 2.4 — ECS foundation and entity placement complete (unit regression verified). Next: Phase 2.5 — Entity rendering.  
**Final regression:** 736 passed, 0 failed, 0 ignored, 0 measured, 17 filtered out, 0.15s. Focused World suite: 56 passed, 0 failed, 697 filtered out, 0.02s.

This is a focused companion to `roadmap.md`, not a replacement for the overall development plan. It records the implemented ECS architecture and the verified Phase 2.4 milestones, including deviations from the initial plan. The independently added sound kind contributes to the regression increase; its source has not yet been reviewed in this discussion.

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

- [x] Adopt Model C component collection (renamed from `ComponentRegistry` to `ComponentStores`): register compiled Rust component types at runtime; no hardcoded field for each type.
- [x] Generic read-only World component lookup and query iteration, with specialized spatial filters built above them.
- [x] Model A for level removal: reject occupied levels; removal never silently destroys entities.

**Current implementation state:** Location is the authoritative spatial component; the Entity record only holds its definition ID. World owns levels, entities, namespace authority and private ComponentStores. The headless placement and lifetime API is implemented and tested. General-purpose controlled component attachment and mutation, rendering, movement, physics, systems and AI controllers remain future work.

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

Implemented module layout (relevant subset):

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
│   ├── component_stores.rs
│   └── tests/
│       ├── mod.rs
│       ├── test_component_store.rs
│       └── test_component_stores.rs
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
        ├── mod.rs
        ├── ...
        └── test_world/
            ├── mod.rs
            ├── fixture.rs
            ├── test_construction.rs
            ├── test_level_insertion.rs
            ├── test_placement.rs
            ├── test_spawn.rs
            ├── test_component_queries.rs
            ├── test_level_queries.rs
            ├── test_anchor_queries.rs
            ├── test_query_consistency.rs
            ├── test_despawn.rs
            ├── test_level_removal.rs
            └── test_integration.rs
```

Later, world-specific systems may live under `world/systems/` or the simulation module; generic query and scheduling machinery may live under `ecs/`. These future boundaries are not yet finalized.

## 4. Core contracts

| Concept | Responsibility |
|---|---|
| RuntimeId<T> | Stable, typed identity in a namespace. |
| NamespaceAuthority | Issue independent namespace ownership tokens. |
| Store<T> | Own independent objects and allocate runtime identities. |
| ComponentStore<E, C> | Associate at most one component C with a typed runtime identity of type E. Does not allocate identities or validate owner existence. |
| ComponentStores<E> | Heterogeneous collection of typed stores, with registration, type-safe recovery and generic owner cleanup. |
| Entity | Minimal runtime record associated with its definition. |
| EntityId | Stable identity of an entity, independent of its components and location. |
| LevelId | Identity of a runtime level. |
| Location | A level identity plus a Position; a data component, not a validator. |
| World | Own runtime stores and component collections and enforce cross-store invariants. |

The component storage design uses a typed, ordered map:

```rust
pub struct ComponentStore<E, C> {
    components: BTreeMap<RuntimeId<E>, C>,
}
```

The full runtime identity is the key; never key by the local integer alone. Core runtime object storage and component storage have different responsibilities. ComponentStores uses a HashMap keyed by TypeId and private type erasure (Any and ErasedComponentStore) to own the typed stores without a field for each component type. The HashMap is not a source of deterministic cross-type simulation order.

- Each component type has its own typed collection.
- Component types are registered using `register<C: 'static>()`; duplicate registration never replaces an existing store. Type erasure is private. Registration is dynamic over compiled Rust types, not arbitrary runtime-generated Rust types.
- A component does not automatically receive its own runtime identity.
- A generic component store cannot establish that its owner exists: the World validates membership, including rejecting foreign and stale owner IDs.
- World exposes controlled mutation operations; mutable access to individual backing stores must not bypass world invariants.
- An entity can possess only one instance of a given component type in the initial design. Multi-valued capability data can later be represented by an appropriate component containing a collection.
- `attach(id, component) -> Result<(), C>` rejects duplicate owner/type attachment, returning the new component unchanged and preserving the original. Controlled replacement policies remain future domain decisions.
- No duplicated authoritative spatial state: Entity no longer stores Position; Location is authoritative. At this stage every World-spawned entity has exactly one Location.
- Components can change without changing EntityId. Future controlled movement between levels in the same World must preserve identity; movement is not yet implemented.
- World operations validate recoverable preconditions before committing related state changes; invalid spawning does not allocate an identity, and rejected level removals preserve world state. Internal invariant violations are not ordinary placement errors.
- Do not use random authority UUIDs to determine simulation behavior, scheduling, or ordering across environments.
- Runtime IDs are not security capabilities; the namespace system is intended to prevent unintended identity aliasing.

## 5. Phase 2.4 — ECS foundation and entity placement (complete)

### 2.4.1 — World ownership architecture

- [x] World-level ownership of entities and levels.
- [x] Levels represent terrain and spatial boundaries.
- [x] Identity is independent of location; no privileged player.

### 2.4.2 — Spatial component and typed component storage

- [x] 2.4.2.1 — LevelId: typed identity for runtime levels.
- [x] 2.4.2.2 — Location: LevelId plus Position, domain data under `world/components/`; no spatial validation inside the component. 634 tests.
- [x] 2.4.2.3 — ComponentStore foundation, independent of World/content.
  - [x] 2.4.2.3.1 — Empty storage construction.
  - [x] 2.4.2.3.2 — Duplicate-rejecting attachment and lookup.
  - [x] 2.4.2.3.3 — Mutable access, removal and ordered iteration.
  - [x] 2.4.2.3.4 — Owner identity/namespace isolation and type-safety coverage. 655 tests.

### 2.4.3 — Minimal runtime World structure and generic component collection

- [x] 2.4.3.1 — LevelStore, reusing generic Store. 658 tests.
- [x] 2.4.3.2 — Construct World with shared Arc<Registry>, own NamespaceAuthority and independent level/entity namespace tokens. Initially explicit Location storage; revised to Model C.
  - [x] Generic heterogeneous component collection, type erasure and typed retrieval.
  - [x] Generic component registration and duplicate-registration protection.
  - [x] Generic `remove_all` cleanup of owner components, ignoring order across component types.
  - [x] Migrate World to the private component collection and automatically register Location; preserve namespace isolation.
- [x] 2.4.3.3 — Controlled level insertion and immutable lookup; reject a level that does not share the same Registry instance; verify independent worlds and stable level IDs. 686 tests.

World can contain multiple levels without a renderer, movement or a scheduler. No public bare entity insertion bypasses placement validation.

### 2.4.4 — Placement validation

- [x] 2.4.4.1 — Zero-based row/column coordinates; top-left anchor.
- [x] 2.4.4.2 — Existing level validation (including unknown/foreign IDs). 689 tests.
- [x] 2.4.4.3 — Anchor boundary validation; reject out-of-bounds and extreme coordinates. 694 tests.
- [x] 2.4.4.4.1 — Generic non-panicking `Registry::try_get`; existing `get` retains its panic contract. 698 tests.
- [x] 2.4.4.4.2 — World-level entity definition validation; membership is local to the active Registry. 701 tests.
- [x] 2.4.4.5 — Naming refinement: ComponentRegistry → ComponentStores, including the module and test filenames. 701 tests, unchanged.

Anchor validity is distinct from terrain walkability, multi-cell footprints and overlap. Detailed collision/physics rules remain Phase 2.6.

### 2.4.5 — Entity placement operations

- [x] 2.4.5.1 — Minimal Entity record: definition ID only; remove Position and migrate tests without duplicating Location state. 699 tests after removal/consolidation of redundant tests.
- [x] 2.4.5.2 — Controlled `World::spawn_entity(def_id, location) -> Result<EntityId, SpawnError>`: validate before allocation, then attach Location. 700 tests.
- [x] 2.4.5.3 — Independent instances, invalid inputs, foreign level and unknown definition checks (definition membership is registry-local), and recoverable-failure consistency, including no identity consumption for invalid placement. 706 tests.

A raw Entity record is not itself placed in the World. Every live entity spawned through the World placement API has exactly one Location. Deliberately unplaced entities and inventory containment remain design decisions.

### 2.4.6 — Generic component-based spatial queries

- [x] 2.4.6.1 — `get_component<C>(id) -> Option<&C>`; owner validation, missing/unregistered component returns None. 711 tests.
- [x] 2.4.6.2 — `query<C>() -> impl Iterator<Item = (EntityId, &C)>`: lazy ordered scan over the requested typed store, filtering live owners. Unregistered types produce empty iterators. 714 tests.
- [x] 2.4.6.3.1 — `entities_on_level(level_id)`, built upon the generic query. 717 tests.
- [x] 2.4.6.3.2 — `entities_at_anchor(location)`, built upon the level query; anchor only, not footprint. 721 tests.
- [x] 2.4.6.4 — Consistency/isolation tests: same coordinates in different levels, foreign worlds, exact component snapshots after rejected placement, and generic/spatial query agreement. 724 tests.

Start with ordered scans; spatial indexes, joins, mutable query APIs and scheduling are deferred. Preserve deterministic iteration within one world.

### 2.4.7 — Entity and level lifetime

- [x] 2.4.7.1 — `despawn_entity(id) -> Option<Entity>`: remove owner and all attached components. 725 tests.
- [x] 2.4.7.2 — Unknown/foreign/stale IDs, physical Location cleanup, identity retirement and preservation of unrelated entities. 729 tests.
- [x] 2.4.7.3 — Model A for ordinary level removal: reject occupied levels rather than cascading entity removal. Optional future relocation or cascade semantics must be explicit.
  - [x] 2.4.7.3.1 — `remove_level(id) -> Result<Level, LevelRemoveError>`. 731 tests.
  - [x] 2.4.7.3.2 — Unknown and foreign levels, removing an unoccupied level while preserving other levels/entities, and identity retirement on reinsertion. 735 tests.

### 2.4.8 — Integration, organization and checkpoint

- [x] 2.4.8.1 — Headless lifecycle integration; `assert_placement_invariants` checks each live spawned entity has exactly one Location, stored Locations have live owners and valid levels/anchors, and generic lookup agrees with the authoritative stored Location. 736 tests.
- [x] 2.4.8.2 — Reviewed `world.rs` and preserved production code. Split 1,992-line World test file into 11 focused test files, a module declaration and shared fixtures; all 56 test bodies preserved. Focused World test filter continues to resolve.
- [x] 2.4.8.3 — Reconcile the main roadmap, ECS roadmap and changelog with the actual verified implementation and deferred work.

**Verification (2026-12-14):**
- Focused World suite: 56 passed, 0 failed, 697 filtered out, 0.02s.
- Full RIPPER regression: 736 passed, 0 failed, 0 ignored, 0 measured, 17 legacy tests filtered out, 0.15s.
- `cargo check --tests --examples` and `cargo test --doc` were recommended; separate final outputs were not reported. Do not represent these commands as verified.
- The independently added sound kind contributes to the test-count increase from Phase 2.3; no sound-source review is included in this milestone.

**Phase 2.4 exit criterion met:** A headless World can own levels and entities, attach authoritative Location components, validate anchor placement, query components/spatial state and remove entities/levels consistently under Model A. The ECS foundation is typed, reusable and ordered within a world. No renderer, movement, scheduler or general public component registration/attachment API is required to satisfy this criterion.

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

- Public controlled registration/attachment/replacement of arbitrary compiled component types through World (internal type-erased registration is already implemented).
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

**2.5 — Entity rendering.** Review existing frame/paint/pixel pipeline and agree on the read-only World-to-Frame interface before coding. Add immutable entity/definition access as needed, use level-specific Location queries, preserve layer and transparency contracts, and settle deterministic overlap ordering. Keep collision and simulation separate. Start from the 736-test RIPPER baseline.

One small, tested step at a time.
