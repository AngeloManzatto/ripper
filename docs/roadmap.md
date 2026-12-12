# RIPPER — Development Roadmap

**Baseline:** 2026-12-09  
**Last updated:** 2026-12-11  
**Status:** Phase 1 complete; Phase 2.1–2.3 complete. Next: 2.4 — Entity placement.

**Current regression baseline:** 572 passed, 0 failed, 17 filtered out, in 0.13s (reported 2026-12-11).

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
- [x] **2.2 — Runtime entity.** Introduced `Entity` with a definition reference and position. Identity is managed externally by storage (Model B), not stored inside the entity. Runtime state remains separate from immutable content definitions.
- [x] **2.3 — Entity storage.** Implemented generic typed storage, allocation, access, mutation, ordered iteration, removal, exhaustion handling and namespace isolation. Completed the namespaced identity integration (Model C).
- [ ] **2.4 — Entity placement.** Integrate entities into `Level`; establish coordinate anchoring, spatial boundaries and placement invariants.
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

**Remaining scope:** No spatial entity placement, world-level authority ownership, persistent identity restoration, transfer between stores, runtime simulation or rendering of stored entities has been implemented in this milestone. Resolve these at their relevant steps. Phase 2.4 is next.

### Milestone B — A living world

- [ ] **2.6 — Spatial collision.** Terrain walkability, independent entity collision masks, multi-cell footprints and movement validation.
- [ ] **2.7 — Actions.** Represent attempted interactions; begin with `Wait` and `Move`. Distinguish available action vocabulary from currently legal actions.
- [ ] **2.8 — Events.** Represent what actually happened following accepted actions; distinguish rejected attempts from successful state changes.
- [ ] **2.9 — Simulation state.** Establish simulation clock, turn management, action execution and controlled state transitions. Keep rejected operations from partially mutating the world.

**Exit criterion:** A deterministic, testable simulation that can process simple actions, enforce physical rules and report resulting events without a graphical window.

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

- World-level ownership of namespace authorities and entity storage; decide how stored entities are associated with levels in 2.4.
- Identity persistence, restoration and transfers between stores, when required (deferred; not part of Phase 2.3).
- Multi-cell coordinate anchoring and placement rules.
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

**2.4 — Entity placement.** First discuss ownership and the relationship of stored entities to `Level`, coordinate anchoring, boundaries and placement invariants. Define one small, testable substep before writing code. The Phase 2.3 checkpoint is 572 passing unit tests.


#####

- Definition ids belong to the registry that issued them. They are plain
  positions, not namespaced; an id from another registry would silently
  point at the wrong definition. Revisit if a second registry ever exists.
- Ids are unique per kind, not across kinds: `terrain/a.json` and
  `entity/a.json` are both `base:a`.
- The maximum layer (`MAX_LAYER`) is defined in the entity checker and will be
  needed by rendering. Define it once, in `content`, at 2.5.
- Wide glyphs (for example emoji) pass validation but a terminal draws them in
  two columns. Not handled.
- The `raw/check/build` skeleton is repeated for three kinds. Consider a
  shared helper before a fourth kind.