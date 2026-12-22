# RIPPER — Masterclass consolidation and return to development

**Date:** 2026-12-20  
**Status:** Architecture decision notebook and proposed development bridge. Not an implementation checkpoint.  
**Companion documents:** `roadmap.md`, `ECS_ROADMAP.md`, `CHANGELOG.md`, `IDEAS.md`, and RIPPER Masterclass Lessons 01–09.

This document consolidates the masterclass, distinguishes agreed principles from proposed designs, and reconnects the work to the existing Phase 2 roadmap. It does not replace the existing roadmap or authorize a broad refactor. Exact API signatures and new milestone details remain subject to reviewing the latest Rust source.

## 1. The central vision

RIPPER is a modular, research-oriented Rust roguelike engine that should support both games and evolving artificial worlds. A world is not required to have an exit, a score, a universal goal, a reward function or a winning condition.

A player is one more eligible entity. Any eligible entity may be assigned a human, scripted, random or intelligent controller. Controllers are independent of the source of decisions. Agents may be given objectives, develop internal policies or simply explore; none of these behaviors is required by the physics.

The research objective is to investigate and observe different forms of intelligence and behavior under consistent, inspectable world laws. Do not infer subjective experience, consciousness or meaning from behavior alone.

The reference spatial size is 128 × 128; it is not a hard-coded engine limit. Preserve the top-left anchor convention and independently defined sprites and collision geometry.

### Four responsibilities that must remain separate

| Participant | Responsibility | Must not imply |
|---|---|---|
| RIPPER simulation | Authoritative state, time, actions, physical and causal rules | Every world must be won or completed |
| Dungeon Master | Generate and validate scenarios, compose mechanisms, propose explicit interventions | Unrestricted writes into the active world |
| Agent/controller | Perceive and make decisions with authorized control | Privileged knowledge of hidden laws |
| Research protocol | Decide what to study, measure, compare and record | Metrics automatically become agent rewards |

A simulation can support survival, exploration, cooperation, curiosity, assigned puzzle objectives, or no assigned objective at all. Practical performance bounds still apply. Stopping a run or measurement window is not the same as an entity dying or a world reaching a terminal state.

## 2. Nine lessons, nine architectural commitments

| Lesson | Main takeaway | Implication for development |
|---|---|---|
| 01 — Systemic game architecture | Build laws around capabilities, not particular entity pairs. | Systems query relevant components; new content reuses existing laws. |
| 02 — Actions, commands and intentions | An action request is not an executed action. | Separate requests, validation, resolution and committed results. |
| 03 — Collision, spatial queries and interaction filtering | Location and spatial indexing select relevant candidates. | Distinguish anchors, footprints, collision masks and contact; indexing is an optimization, not authority. |
| 04 — Components, systems and gameplay rules | Components hold state; reusable systems implement behavior. | Avoid one large interaction loop and actor-specific branches. |
| 05 — Events and reactive architecture | Events communicate committed facts; effects have explicit causal boundaries. | Use controlled event queues, state reconciliation and conflict policies. |
| 06 — Simulation scheduling, time and determinism | Logical time is independent of frame and wall-clock time. | Step without a renderer; define dependencies, batches, priorities and reproducible inputs. |
| 07 — Affordances, controllers and agent intelligence | Entity, controller and cognition are independent responsibilities. | Transferable control, permitted observations, interchangeable strategies and private memory. |
| 08 — Data-driven behavior and emergent gameplay | Tested native primitives can be combined into novel mechanisms. | Model B + C: configurable systems plus validated composable conditions, effects and temporal rules. |
| 09 — Scenario design and scientific experimentation | Evaluation is independent of simulation and learning. | Controlled families, adaptive training, held-out evaluation, reproducible traces, optional goals and ongoing worlds. |

## 3. Architectural decisions

### Confirmed directions

- No privileged player entity; control may be reassigned to eligible entities.
- Retain typed namespaced runtime identities, generic storage and ECS; do not redo the foundations simply because a later layer is being designed.
- Independent simulation scheduling and graphical game loop; headless execution is mandatory.
- A request may legitimately fail. Do not expose feasibility hints, hidden rejection reasons, hidden states, solution witnesses or internal event traces to research agents. Syntactic validity checks remain mandatory for the engine, without leaking hidden feasibility.
- Model B + C for controllers: in-world capabilities may live in components; decision-making sources and controller assignments are independent. Exact memory ownership remains open.
- Model B + C for mechanisms: native Rust primitives and reusable systems, combined by validated declarative rules. No scenario-specific branches when a reusable mechanism is appropriate.
- Model B + C for generation: controlled scenario families and adaptive curriculum. Keep training and independent evaluation distinct.
- A world may continue without a universal objective, exit or reward. Do not make termination a requirement of the simulation core.
- One small, tested step at a time. Make decisions at the relevant boundary rather than implement every anticipated abstraction up front.

### Recommended designs, not yet finalized

- Explicit simulation phases, with batch proposal resolution for actions intended to be simultaneous. Sequential initiative is also an intentional policy, not an accidental iteration order.
- Controlled event buffering, state-driven relations, change detection and bounded processing. Rules propose effects; authoritative systems validate and commit them.
- Declarative conditions, effects, references and state machines. A definition may be shared; per-instance state is independent.
- Independent Dungeon Master generating validated proposals. Randomness is explicit; scenario intervention during a run is a scheduled, recorded request rather than arbitrary mutation.
- Separate agent experience and privileged research trace. Scenario objectives, rewards and measurements are separate.
- Headless research interface and graphical presentation over the same simulation.
- Document reproducible manifests, action transcripts, state snapshots and versioned content. Exact cross-platform reproducibility and identity restoration need explicit contracts.
- Start with simple implementations behind durable boundaries; measure performance before choosing indexing structures, parallel execution or scripting.

### Open decisions (do not settle prematurely)

- Footprint bounds, terrain blocking, occupancy masks, touching versus overlap, swept movement, chains and swaps; multi-agent conflict priorities.
- Exact action representation, optional 0–255 external codes, contextual targeting and parametrized requests. Codes need not match internal command types.
- Controller identity/ownership, authorization at processing time and handover semantics.
- Logical clock representation, advancement, simultaneous action boundaries, rejection/time cost, event ordering and budgets.
- Observation formats, spatial visibility, acoustic feedback and permitted diagnostics.
- Rule schema/interpreter, conflict resolution, temporal state, cycles and reference binding.
- Snapshot/persistence semantics, research API and controlled live intervention policy.
- How experimental families, task solvability and open-ended behavior will be assessed.

## 4. Conceptual layers

```text
Application / presentation                Research orchestration
    | read committed state                | instantiate, step, measure
    v                                     v
World-to-frame / input adapters         Scenario / Dungeon Master
    |                                     | validated specification
    |                        Agent / controller
    |                        | permitted observations / action requests
    |                        v
    +------------------> Simulation
                         Logical clock / scheduler / action resolution
                         Events / rule execution / effect reconciliation
                              |
                              v
                         World
                         Levels / entities / components / placement / collision
                              |
                              v
                         Foundation
                         Core / typed IDs / stores / ECS / content / packs / loader
```

These are responsibilities, not a prescription for module paths or a strict single-file hierarchy. The simulation owns authoritative transitions; application pacing and agent computation do not implicitly determine them. World maintains invariants; generic ECS need not depend on world-specific data types. Scenario specification validation may use privileged state, but the controller-facing interface may not.

## 5. Two complementary research modes

| Topic | Bounded experiment | Continuing world study |
|---|---|---|
| Initial state | Reproducible scenario and snapshot | Initial scenario or resumed state |
| Objectives | Optional predefined task | May be absent or self-directed |
| End | Goal, scenario failure, budget or external termination | Researcher stops or pauses measurement; world need not end |
| Measurements | Success, efficiency, transfer, failure modes | Exploration, behavioral diversity, interaction, adaptation and change over time |
| Generation | Fixed or adaptive tasks, separated evaluation | Configured initial conditions and explicit logged interventions |
| Reset | Explicit experiment operation | Optional; continuity can be preserved |

An episode is a convenient protocol unit, not a universal requirement. A finite measurement window does not imply a reset or reward. A research metric is not necessarily exposed to controllers. Distinguish a legitimate unsuccessful action, a scenario failure, an exhausted experimental budget and a simulation defect.

### Minimal evidence contract

- Agent record: permitted observation before, submitted action, permitted observation after, optional permitted feedback.
- Research record: exact scenario, versioned content, actual actions, internal events and committed state, experimental measures and diagnostics. It remains private from participating controllers.
- Reproduce the relevant state and inputs; a random seed alone is insufficient. Namespace UUIDs must not determine game behavior across independently instantiated worlds.
- Compare equivalent observation/action budgets and use held-out structures appropriate to the research question; random and scripted baselines are useful. A privileged solver is a different evaluation condition.
- A valid generated world is not necessarily solvable or scientifically informative. For objective-oriented tasks assess solvability and discoverability under the allowed observations. For continuing worlds assess bounded execution, stability and research quality rather than requiring an exit witness.
- Preserve rare but potentially informative transitions. Do not automatically classify them as noise.

## 6. Where the actual project was paused

The retained Phase 2.4 roadmap snapshot (2026-12-14) records the foundation, runtime/entity identity, namespaces, generic stores, world ownership, Location, component registration/query/cleanup and lifetime management as complete. It records 736 unit tests passing at that checkpoint and a 56-test focused World suite.

After that snapshot the user reported successful Phase 2.5 rendering integration: **753 tests passed, 0 failed, 17 filtered out**, and confirmed correct terrain and entity glyph/color rendering. The current code and test result have not been independently rerun or reviewed after those reports. The latest source must be checked before declaring an updated checkpoint. The sound kind was added separately and has not been reviewed here.

We should not restart Phase 2 or rewrite World or ECS. The existing roadmap already has the next appropriate entry: **2.6 — Spatial collision**.

## 7. Proposed bridge to the existing roadmap

Keep the original milestone numbering. These are short descriptions of the deliverables and checkpoints, not a mandate to implement every line now.

| Milestone | Proposed exit criterion | Current status |
|---|---|---|
| 2.5 — Entity rendering checkpoint | Verify current baseline, read-only World-to-Frame and example compilation; update completed documentation. | Reported functional; reconcile docs and latest source. |
| 2.6 — Spatial collision | Independently validated geometry, terrain, entity overlap and candidate lookup; no renderer dependency. | Next substantive milestone. |
| 2.7 — Actions | Typed requests for Wait and Move; explicit validation and result semantics, no actor-specific logic. | Planned. |
| 2.8 — Events | Typed committed outcomes and rejection diagnostics, initially small event buffer with explicit lifecycle. | Planned. |
| 2.9 — Simulation | Minimal logical clock, deterministic headless step, explicit conflict/phase semantics. Validate move and wait end to end. | Planned. |
| 2.10 — Controllers | Independent assignments, stale/foreign control rejection, permitted observation interface; basic scripted/random adapters. | Planned. |
| 2.11 — Application loop | Graphical and headless hosts use the same step API; inputs, animation and rendering do not advance logical time accidentally. | Planned. |

Details may be interleaved when a real dependency requires it (e.g. movement validation and action resolution), but preserve clear deliverables and don't implement a speculative all-purpose engine.

### Later milestones (working outline; exact numbering to approve later)

1. **Composable mechanisms:** one primitive pressure plate + door relation, explicit state changes and effects; then combinations, temporal state and bounded reactions. Validate before instantiating. Add multi-cell and multi-agent conflict cases when relevant.
2. **Scenario and research harness:** instantiate scenario specs; support optional objective evaluation, headless stepping, measurement windows, snapshots and private research logs. First controlled experiment and deterministic replay.
3. **ARC Research Lab connection:** external observation/request interface with no privileged information; compare at least a random baseline and a scripted or memory-based controller. Record permitted before/action/after experiences.
4. **Dungeon Master:** generate controlled scenario families through validated composition; add adaptive curricula, held-out evaluation, and controlled interventions. An evolving world is not required to terminate merely because a measurement ends.

A future phase should only introduce a rule interpreter, full scheduling graph, scripting language, general persistence or distributed execution when it has a concrete use case. None of those are the next step.

## 8. Next actionable step: return to Phase 2.6

### 2.5 checkpoint (short, no implementation)

Ask for the latest relevant code or source tree, especially `world/world.rs`, `world/components/location.rs`, `world/level.rs`, `content/defs/entity.rs`, `content/defs/terrain.rs`, the collision-mask and grid/position types if separate, plus current spawning and rendering tests. Existing saved copies may have been superseded.

Run the existing RIPPER regression command, `cargo check --tests --examples` and `cargo test --doc` if applicable. Record actual results. Reconcile existing roadmap/changelog only once verified. Do not overwrite completed milestone documents without reviewing the current versions.

### 2.6.1 — Spatial geometry contract (first proposed code change)

**Problem:** the existing Location describes the top-left anchor of an entity. An anchor alone cannot identify all occupied or solid cells of a multi-cell sprite/collider.

**Scope:** review existing collision-mask representation and define the smallest reusable, read-only mapping between a location, an explicit collision mask and world cells. Decide boundary and overflow behavior. Keep visual dimensions and physical occupancy separate. Use checked arithmetic for coordinate translation and preserve authoritative Location.

**Focused tests (proposed):**
- A 1×1 solid collider at a valid anchor.
- A 2×2 mask with a non-solid cell; only solid cells contribute to the collider.
- A location near an edge of a level without overflow or panic.
- Extreme row/column inputs; explicit checked result rather than wrapping.
- Same coordinates on separate LevelIds remain distinct when interpreted by World.

Do not change spawn or movement rules, implement a spatial index, introduce event processing, or define controllers in this first step. Exact test expectations must follow the reviewed collision contract; mask boundary policy is not yet decided.

Once the geometry contract is agreed and tested, progress gradually to terrain collision, entity overlap and read-only move feasibility. Plan consistent atomic updates before committing movement. A future spatial index must agree with the authoritative component state and have consistency tests.

### Definition of done for each substep

- Discuss the semantics and minimal responsibility first.
- Use the project's established Rust formatting, including section banners.
- Implement one small change in the correct module; use targeted tests.
- Run the full regression suite and applicable example/doc checks.
- Confirm actual test counts and update the roadmap/changelog.
- Stop before the next milestone until the current one is understood.

## 9. Working principle

> RIPPER should create worlds in which behavior can emerge, not worlds in which every entity is forced to chase an exit.

The Almighty Dungeon Master is the destination of a sequence of well-tested engineering decisions, not the first module we need to write. Preserve this vision while making the next Rust change small enough to understand completely.
