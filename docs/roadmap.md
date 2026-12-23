# RIPPER — Development Roadmap

**Baseline:** 2026-12-09  
**Last updated:** 2026-12-14  
**Status:** Phase 1 complete; Phase 2.1–2.4 complete. Next: 2.5 — Entity rendering.

**Current regression baseline:** 736 passed, 0 failed, 0 ignored, 0 measured, 17 legacy tests filtered out, in 0.15s (reported 2026-12-14). Focused World suite: 56 passed, 0 failed, 697 filtered out, in 0.02s.

This is a living development plan. `IDEAS.md` records ideas and research directions; `CHANGELOG.md` records completed changes. This roadmap records planned work and milestones. Update it as decisions are made and steps are verified.

## Phase 1 — Foundation (completed)

- [x] 1.1 — Position
- [x] 1.2 — Offset
- [x] 1.3 — Grid iteration
- [x] 1.4 — Grid dimension safety
- [x] 1.5 — Definition ID naming
- [x] 1.6 — Loader construction guarantees
- [x] 1.7 — Loader validation tests
  - [x] 1.7.1 — Missing palette entries
  - [x] 1.7.2 — Collision dimensions
  - [x] 1.7.3 — Collision characters
  - [x] 1.7.4 — Error accumulation
- [x] 1.8 — Sprite composition semantics
- [x] 1.9 — RGB output semantics

Phase 1 closing regression: **426 passed, 0 failed, 17 filtered out**, in 0.10s. The final examples compilation check after the RGB rename was recommended but not explicitly confirmed.

## Phase 2 — Runtime architecture

Transform RIPPER from an engine that defines, validates and displays content into an engine that simulates a living world. Support independent entities, spatial interactions, actions, events, controllers and graphical or headless execution. No privileged player entity.

### Milestone A — A populated world

- [x] **2.1 — Runtime entity identity.** Introduced `EntityId`, distinct from `EntityDefId`, and sequential allocation without identity reuse.
- [x] **2.2 — Runtime entity.** Introduced `Entity` with a definition reference and position; Phase 2.4 later moved Position into the ECS Location component, leaving a minimal definition-associated record. Identity is managed externally by storage (Model B), not stored inside the entity. Runtime state remains separate from immutable content definitions.
- [x] **2.3 — Entity storage.** Implemented generic typed storage, allocation, access, mutation, ordered iteration, removal, exhaustion handling and namespace isolation. Completed the namespaced identity integration (Model C).
- [x] **2.4 — Entity placement and ECS foundation.** World owns runtime entities and levels; Location is the authoritative spatial component. Implemented generic component storage, component queries, validated spawning, spatial queries, lifetime management and integration tests. See `ECS_ROADMAP.md`.
- [ ] **2.5 — Entity rendering.** Paint sprites over terrain, respecting layers, transparency and opaque solid cells. Define deterministic ordering where needed.

**Exit criterion:** A level containing multiple independently identified and rendered entities, including instances sharing a definition.

#### Phase 2.3 — Completed implementation detail

- [x] Generic typed runtime IDs and sequential allocators; independent of content definition IDs.
- [x] Generic `Store<T>` and world-level type aliases for entity identities, allocators and storage.
- [x] Model B: the store owns identity-to-object associations; `Entity` contains state, not its own runtime ID.
- [x] Insertion, retrieval, mutable access, iteration, removal and stale-ID handling.
- [x] Allocation exhaustion returns the original object without modifying the store; removed IDs are not reused.
- [x] **2.3.11 — Namespaced runtime identities (Model C)**
  - [x] 2.3.11.1 — Generic runtime identity
  - [x] 2.3.11.2 — Generic identity allocator
  - [x] 2.3.11.3 — AuthorityId
  - [x] 2.3.11.4 — NamespaceId
  - [x] 2.3.11.5 — NamespaceAuthority and NamespaceToken
  - [x] 2.3.11.6 — Extend `RuntimeId<T>`
  - [x] 2.3.11.7 — Update `IdAllocator<T>`
  - [x] 2.3.11.8 — Update `Store<T>`
  - [x] 2.3.11.9 — Migrate entity infrastructure
  - [x] 2.3.11.10 — Cross-namespace regression tests

**Exit checkpoint (2026-12-11):** 572 RIPPER unit tests passed, 0 failed, 17 filtered out, in 0.13s. The coordinated migration from 560 to 572 tests completed steps 2.3.11.6–2.3.11.10. These are retained as distinct roadmap steps even though they were implemented together. Final post-migration documentation tests and examples compilation were recommended but have not been separately confirmed.

**Identity contract:** A runtime identity comprises an authority ID, namespace number, local object number and Rust object type. Each authority generates a UUID v4 and issues sequential namespaces; a non-copyable, non-cloneable token is consumed when constructing an allocator or store. There is no implicit default namespace. Local numbers remain deterministic and are never reused by a live allocator; equal local numbers in independent namespaces or authorities do not identify the same object. UUID uniqueness is probabilistic, not a mathematical guarantee. Runtime IDs are identity values, not security capabilities.

**Scope at the 2.3 checkpoint:** Spatial entity placement and world-level authority ownership were subsequently completed in 2.4. Persistent identity restoration, transfers between independent worlds, simulation and rendering of stored entities remain outside that milestone.

#### Phase 2.4 — Completed implementation detail

- [x] 2.4.1 — World ownership (Model B): World owns independent level and entity stores and shares one immutable content registry with its levels.
- [x] 2.4.2 — `LevelId`, authoritative `Location` (level ID plus zero-based top-left anchor) and generic `ComponentStore<E, C>`.
- [x] 2.4.3 — `LevelStore`, minimal World, runtime registration of compiled component types through type-erased `ComponentStores<E>`, generic cleanup and validated level insertion.
- [x] 2.4.4 — Level, anchor and definition validation; safe generic `Registry::try_get`; rename `ComponentRegistry` to `ComponentStores`.
- [x] 2.4.5 — Minimal Entity record, controlled spawning with `SpawnError` and recoverable-failure consistency.
- [x] 2.4.6 — Generic read-only `get_component<C>` and `query<C>`, level and anchor queries, consistency and cross-world isolation.
- [x] 2.4.7 — Controlled entity despawning with generic component cleanup, identity retirement, and occupied-level rejection (Model A).
- [x] 2.4.8 — Full lifecycle integration, review of `world.rs`, 56-test World suite split into 11 focused test modules without changing test bodies, and milestone documentation.

**Exit checkpoint (2026-12-14):** 736 RIPPER unit tests passed, 0 failed, 0 ignored, 0 measured, 17 legacy tests filtered out, in 0.15s. The focused World suite passed all 56 tests in 0.02s (697 filtered out). The independently added sound kind contributes to the increase from the 572-test Phase 2.3 baseline; its source was not reviewed as part of this milestone. Separate final examples-compilation and documentation-test results were requested but not reported; the unit regression and test reorganization are verified.

**Placement and lifetime contract:** Every entity spawned through the public World API has exactly one Location. All recoverable placement failures are handled before allocation or attachment; rejected requests preserve existing state. Level and entity IDs remain namespace-isolated and are never reused by live allocators. Despawning removes owned components; ordinary level removal rejects occupied levels rather than destroying entities. Definition ID membership is checked within the active registry; definition IDs themselves do not identify their source registry.

**Deferred:** Movement, full footprints and collision, mutable component queries and arbitrary component attachment through World, cross-world transfers, reference/relationship cleanup, spatial indexes, generic joins, systems/scheduling, rendering, and external binary asset management. No privileged player is introduced.

### 2.6 — Spatial infrastructure

- [x] 2.6.1 — Spatial geometry contract
- [x] 2.6.2 — Footprint resolution and boundary validation
- [x] 2.6.3 — Terrain collision detection
- [x] 2.6.4 — Entity overlap detection
- [x] 2.6.5 — Spatial indexing
  - [x] Sparse bidirectional index
  - [x] Insertion, removal and replacement
  - [x] Index reconstruction
  - [x] Indexed overlap queries
  - [x] World ownership and lifecycle synchronization
- [x] 2.6.6 — Placement and movement feasibility
  - [x] Placement geometry resolution
  - [x] Terrain obstruction enumeration
  - [x] Combined placement assessment
  - [x] Runtime entity movement assessment
  - [x] Relative movement assessment
  - [x] Regression and consistency tests
- [x] 2.6.7 — Spatial integration implementation
  - [x] Spawn geometry integration
  - [x] World relocation primitive
  - [x] Public atomicity regression tests
  - [x] Cross-level relocation
  - [x] Focused spatial integration regression
  - [ ] Final full regression and white-box verification

#### Architectural contracts

- Location is the authoritative spatial component.
- SpatialIndex is derived from authoritative world state.
- Entity identity is preserved during relocation.
- Solid footprint geometry is independent of sprite geometry.
- Spatial assessments do not mutate world state.
- Spatial intersections are information, not gameplay decisions.
- Recoverable relocation failures preserve world state.
- Agents must not receive privileged internal assessments.
- No entity is privileged as the player.

#### Verification

- Focused spatial tests: 138 passed, 0 failed.
- Projected full regression: 893 passing tests.
- Final full regression: pending.

### 2.7 — Actions (completed)

- [x] 2.7.1 — Action code foundation
- [x] 2.7.2 — Strongly typed action intentions
- [x] 2.7.3 — Action requests and actor identity
- [x] 2.7.4 — Configurable action bindings
- [x] 2.7.5 — Action vocabulary management
- [x] 2.7.6 — Action resolution and error semantics
- [x] 2.7.7 — Action request collection infrastructure
- [x] 2.7.8 — Integration and regression tests
- [x] 2.7.9 — Milestone documentation

#### Architectural contracts

- Action codes have no intrinsic gameplay meaning.
- Different vocabularies may assign different meanings
  to the same action code.
- Action intentions are strongly typed.
- Requests preserve the runtime identity of their actor.
- Constructing a request does not authorize control.
- Resolution does not execute actions.
- Duplicate requests are preserved.
- Submission order does not establish execution priority.
- Internal action semantics and diagnostics are not
  automatically exposed to research agents.

#### Deferred integration

- Contextual vocabulary selection and controlled switching.
- Vocabulary identity and version tracking for replay.
- Controller ownership and authorization.
- Dynamic capabilities and action eligibility.
- Simulation scheduling and conflict resolution.
- Action execution and event generation.

#### Verification

- Focused action regression: 38 passed, 0 failed.
- Full regression: 931 passed, 0 failed, 17 filtered out.

#### Next milestone

2.8 — Events

### Milestone C — A controllable world

- [ ] **2.10 — Controllers.** Separate decision-making from entity state. Introduce human and simple autonomous controllers; prepare an interface for learning agents and transferable control.
- [ ] **2.11 — Game loop.** Evolve the existing prototype into a reusable component. Separate input, decisions, simulation, observations, animation and presentation. Support graphical and headless execution with the same rules.

**Exit criterion:** Different controllers can interact with the same simulation, independently of presentation.

## Architectural principles

| Principle | Consequence |
|---|---|
| No privileged player | Any eligible entity may be controlled. |
| Definition != instance | Many runtime instances may share one immutable definition. |
| Identity != object state | Typed runtime identities are managed externally by generic storage. |
| Identity uniqueness != simulation determinism | Namespace isolation prevents accidental aliasing; random authority IDs must not determine simulation scheduling or ordering between environments. |
| Entity != controller | Decision-making is separate from physical state. |
| Entity != component | Entity identity and definition are independent of runtime capabilities. Location is authoritative; World owns and validates entity/component lifetimes. |
| Appearance != physics | Sprites and collision masks are independent. |
| Action != event | Intention is distinct from consequence. |
| Simulation != rendering | World evolution does not require a window. |
| Tick != frame | Animation timing does not determine simulation timing. |
| World state != observation | Agents need not have access to all world information. |
| Event != reward | The engine reports outcomes; learning systems evaluate them. |
| Data before code | Prefer validated data-driven definitions over hardcoded content. |

Conceptual dependency sequence (not finalized Rust module boundaries):

```text
Core / Content / Packs / Loader
             |
Runtime world: terrain, entities, placement, collision
             |
Simulation: actions, rules, events, state
             |
Controllers and game loop
             |
Graphical or headless execution
```

Rendering reads world state and does not determine simulation rules. Keep `grid_world` as legacy code; develop RIPPER independently. The reference world size is 128 x 128, not a fixed engine limit.

## Research connection — ARC-3

The runtime should enable experiments with programmatic memory and different observation spaces. Record observations before and after an attempted action rather than only the resulting state. Keep internal events distinct from information actually exposed to an agent.

```text
Observation before + attempted action + observation after
                         |
                     Experience
                         |
                 Programmatic memory
```

Future generated content must be parsed, validated and constructed before it can affect active game state. Runtime rules must also be checked before committing changes. Invalid content must not partially mutate the world. Dynamic content admission itself is not a Phase 2 deliverable.

## Deliberately deferred

- Combat, health and damage.
- Inventory and equipment.
- Procedural level generation.
- Dungeon Master-generated mechanics.
- Field of view and individual HUDs.
- Persistent knowledge and programmatic memory.
- Neural networks and reinforcement learning.
- POET-style environment evolution.
- Full glyph rasterization for RGB observations.

## Open decisions

Resolve each at the relevant step rather than implementing speculative abstractions:

- Identity persistence, restoration and transfers between stores, when required (deferred; not part of Phase 2.3).
- Multi-cell footprint and collision rules (top-left anchor convention is already settled).
- Rendering order for overlapping entities on the same layer.
- Turn scheduling, rejection semantics and simulation clock.
- Controller interface and observation boundaries.

## Development methodology

1. Discuss responsibility and semantics.
2. Implement the smallest useful component.
3. Write focused unit tests.
4. Run the complete RIPPER regression suite; check examples when public interfaces change.
5. Confirm completion, update this roadmap and record changes in `CHANGELOG.md` before advancing.

One small, tested step at a time. Avoid unnecessary abstractions and large speculative refactorings.

## Next step

**2.5 — Entity rendering.** First review the rendering pipeline and agree on a read-only World-to-Frame interface. Define immutable entity lookup and how level-specific Location queries feed sprite painting; settle overlap/layer ordering and transparent composition before implementation. Preserve the separation between rendering and physics. Start one small, tested substep at a time; the Phase 2.4 regression baseline is 736 passing unit tests.
