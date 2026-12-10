# RIPPER — Development Roadmap

**Baseline:** 2026-12-09  
**Status:** Phase 1 complete; Phase 2 proposed, not yet implemented.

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

Last reported regression: **426 passed, 0 failed, 17 filtered out**, in 0.10s. The final examples compilation check after the RGB rename was recommended but not explicitly confirmed.

## Phase 2 — Runtime architecture

Transform RIPPER from an engine that defines, validates and displays content into an engine that simulates a living world. Support independent entities, spatial interactions, actions, events, controllers and graphical or headless execution. No privileged player entity.

### Milestone A — A populated world

- [x] **2.1 — Runtime entity identity.** Introduce `EntityId`, distinct from `EntityDefId`. Decide allocation, lifetime and stale-ID policy before implementation.
- [ ] **2.2 — Runtime entity.** Introduce minimal instance state: identity, definition reference and position. Keep mutable state separate from immutable definitions.
- [ ] **2.3 — Entity storage.** Create, retrieve, modify, iterate and remove instances. Prevent stale identities from referring to unrelated entities.
- [ ] **2.4 — Entity placement.** Integrate entities into `Level`; establish coordinate anchoring, spatial boundaries and placement invariants.
- [ ] **2.5 — Entity rendering.** Paint sprites over terrain, respecting layers, transparency and opaque solid cells. Define deterministic ordering where needed.

**Exit criterion:** A level containing multiple independently identified and rendered entities, including instances sharing a definition.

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

- Runtime ID representation, allocation, lifetime and stale-ID handling.
- Entity storage strategy and module boundaries.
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

**2.1 — Runtime entity identity.** Discuss the representation, allocation and lifetime of `EntityId` before writing code.
