# RIPPER — Changelog

What changed and when, oldest first. The ideas themselves live in `docs/IDEAS.md`; this file only records history. Add a line whenever the engine, a decision or an idea changes.

- **2026-11-20** — File created from the eight ideas of the walk, plus additions and references.
- **2026-11-20** — I-07: the reference is Rain World (it had been written down as "Cat World"); added what that kind of ecosystem would ask of the engine.
- **2026-11-20** — New idea I-09 (a learned generator for entity symbols); I-02 now points to it.
- **2026-11-21** — Engine reorganized into layers (`core`, `content`, `packs`, `world`, `render`); `Registry` became `Content` with a generic `Table<D>`; first `Level` and first terminal picture. Foundations table and dependency picture updated; engine map and decisions added; the entity bridge dropped; parking lot extended.
- **2026-11-22** — Colour plan agreed: RGB as hex strings, foreground and background required on terrain, a `Frame` of cells as the common source for terminal, image and Python outputs. I-02 gains transparent pixels and the palette thought.
- **2026-11-22** — Colour in the data pipeline is complete: `Color` (hex strings), required `fg_color` and `bg_color` on terrain, checked by the validator and parsed in build; shared test fixtures. `Cell` and `Frame` (`Grid<Cell>`) created.
- **2026-11-23** — Vocabulary settled: *paint* writes cells into a frame, *render* turns a finished frame into an output. `paint_terrain` and `paint_level`, `frame_to_text` and `frame_to_ansi` added; the old `draw_terrain` was removed and its tests moved. `examples/show_level` now prints a coloured map: the first coloured picture on screen.
- **2026-11-23** — The ideas registry and the changelog were split into two files. New idea I-10 (a collision mask on entities). The foundations table, engine map and parking lot were brought up to date.
- **2026-11-23** — Pixel readers `frame_to_rgb`, `scale_rgb` and `pack_rgb`; `examples/show_window` opens a real window (`minifb` as a dev-dependency) and shows the level as coloured blocks. First picture outside a terminal, built end to end from the pack data. Glyph shapes in the window and the Python bridge are still to do.
- **2026-12-08** — Phase 1.1: added `Position` with zero-based `row` and `col` coordinates; migrated `Grid::in_bounds`, `get` and `get_mut` and their callers to the new type. Added position tests; 380 RIPPER tests passed.
- **2026-12-08** — Phase 1.2: added signed `Offset` and `Position::offset`, using checked arithmetic to reject coordinate underflow and overflow. 390 tests passed.
- **2026-12-08** — Phase 1.3: added `Grid::len`, `is_empty`, `iter`, `iter_mut` and row-major `positions`. 400 tests passed.
- **2026-12-08** — Phase 1.4: protected `Grid::new` against dimension multiplication overflow using `checked_mul`; tested zero-sized grids, 128 × 128 grids and overflowing dimensions. 405 tests passed.
- **2026-12-08** — Phase 1.5: renamed `TerrainId` and `EntityId` to `TerrainDefId` and `EntityDefId` to distinguish immutable content definitions from future runtime instances. The generic `Id<D>` remains unchanged. 405 tests passed.
- **2026-12-08** — Phase 1.6: strengthened terrain and entity construction guarantees. Invalid external data returns diagnostics before construction; impossible failures after successful validation are treated as internal invariant violations rather than silently ignored. 405 tests passed.
- **2026-12-08** — Phase 1.7.1: added tests for missing palette entries, diagnostic deduplication, transparent cells and entirely empty sprites. 410 tests passed.
- **2026-12-08** — Phase 1.7.2: added collision mask dimension tests covering too few or too many rows, incorrect row widths, multiple dimension errors and explicitly empty masks. An omitted mask remains valid. 416 tests passed.
- **2026-12-08** — Phase 1.7.3: added collision character tests covering invalid characters, repeated and distinct errors, uppercase characters, whitespace and simultaneous dimension and character errors. Only `x` and `.` are accepted. 422 tests passed.
- **2026-12-08** — Phase 1.7.4: tested independent terrain and entity construction with pre-existing diagnostics and preservation of earlier errors when new errors are appended. Invalid definitions must not enter the game through the loader. Phase 1.7 complete; 425 tests passed.
- **2026-12-08** — Phase 1.8: hexadecimal-only entity palette entries now represent opaque solid colour cells (`glyph: Some(' ')`) rather than background overlays (`glyph: None`). Transparent cells still inherit all channels; visual opacity remains independent of collision. Updated the `block` test helper and added a regression test. 426 tests passed.
- **2026-12-08** — Phase 1.9: renamed `frame_to_rgb` to `frame_to_background_rgb` to make its background-only representation explicit. Glyphs and foreground colours are not rasterised; output behaviour is unchanged. Full glyph rasterisation deferred until needed.
- **2026-12-08** — Phase 1 (Foundation) complete: 426 RIPPER tests passed, zero failures, 17 legacy tests filtered out, in 0.10s. Phase 2 (Runtime architecture) is the next milestone; runtime entity identity is the proposed first step. No Phase 2 implementation yet.

<!-- Phase 2 entries below were consolidated on 2026-12-11; dates are the documentation checkpoint, not necessarily the individual implementation dates. -->

- **2026-12-11** — Phase 2.1: introduced runtime entity identity separately from content definition identity. Sequential allocation begins at zero, rejects exhaustion rather than wrapping and never reuses an issued local ID. The complete runtime identity design was subsequently generalized and namespaced in Phase 2.3.
- **2026-12-11** — Phase 2.2: introduced runtime `Entity` state (definition reference and position). Adopted Model B: identity belongs to the store association, not to the entity instance. Multiple instances may share one immutable definition; no privileged player object is introduced.
- **2026-12-11** — Phase 2.3: generalized runtime infrastructure into `RuntimeId<T>`, `IdAllocator<T>` and `Store<T>`, with entity-specific aliases in the world module. Generic storage owns objects in a `BTreeMap` and supports insertion, retrieval, mutable access, ordered iteration and removal. Removed identities are not reused. Insertion exhaustion returns the original object unchanged and preserves existing storage; white-box tests cover boundary and exhaustion behavior.
- **2026-12-11** — Phase 2.3.11.1–2.3.11.2: established generic typed runtime IDs and allocators, without requiring object type `T` to implement identity traits.
- **2026-12-11** — Phase 2.3.11.3: introduced UUID v4-backed `AuthorityId` to distinguish independent identity authorities. Authority identifiers provide probabilistic uniqueness, not an absolute guarantee.
- **2026-12-11** — Phase 2.3.11.4: introduced `NamespaceId`, pairing an authority ID with a local namespace number.
- **2026-12-11** — Phase 2.3.11.5: introduced `NamespaceAuthority` and exclusive `NamespaceToken`. An authority issues sequential namespace tokens without reuse; tokens cannot be cloned or copied. The namespace infrastructure reached a reported baseline of 560 passing tests.
- **2026-12-11** — Phase 2.3.11.6: extended `RuntimeId<T>` to include its namespace. Equality, hashing, ordering and debugging now use the full namespace and local number; Rust types still distinguish object kinds. Constructing an identity value is not the same as allocating or reserving it.
- **2026-12-11** — Phase 2.3.11.7: updated `IdAllocator<T>` to consume a namespace token, retain its namespace, and issue sequential namespaced IDs. Independent allocators have equal local sequences but distinct complete identities. Removed the implicit default allocator.
- **2026-12-11** — Phase 2.3.11.8: updated `Store<T>` to consume a token at construction and expose the namespace. Existing map keys now include the complete runtime identity, so foreign IDs cannot retrieve, mutate or remove local objects. Removed the implicit default store.
- **2026-12-11** — Phase 2.3.11.9: migrated entity identity, allocator and storage usage and associated tests to the new identity contract. Entity state and world type aliases remain conceptually unchanged.
- **2026-12-11** — Phase 2.3.11.10: added cross-namespace and cross-authority regression tests, including collection consistency, foreign retrieval/mutation/removal, and retiring identities after destroying and recreating a store under a single authority. Added compile-fail documentation examples for one-time token consumption. The coordinated migration of 2.3.11.6–2.3.11.10 added 12 unit tests, preserving prior coverage.
- **2026-12-11** — **Phase 2.3 complete; Milestone A remains in progress.** Verified RIPPER regression: **572 passed, 0 failed, 0 ignored, 0 measured, 17 filtered out**, in **0.13s**. Separate post-migration examples compilation and documentation test results were not reported. Identity/namespace isolation is now implemented; random authority IDs must not influence simulation behavior. Persistent identity restoration, world-level ownership and spatial placement remain outside the completed scope. Next: Phase 2.4 — Entity placement (design discussion first, one small tested step at a time).

<!-- Phase 2.4 entries below were consolidated on 2026-12-14; dates are the documentation checkpoint, not necessarily individual implementation dates. -->

- **2026-12-14** — Phase 2.4.1: adopted World ownership (Model B). Levels describe physical environments rather than owning entities. Any eligible entity can be controlled; no privileged player is introduced. The independently added sound content kind brought the reported baseline to 630 tests before Location implementation; sound source was not reviewed in this checkpoint.
- **2026-12-14** — Phase 2.4.2: introduced `LevelId = RuntimeId<Level>`, `world/components/Location` (level identity and Position), and generic `ecs/ComponentStore<E, C>`. Stores use ordered full runtime-ID keys, allow at most one component of each type per owner, reject duplicate attachment without replacing state, and support typed access, mutation, iteration and removal. Tested component isolation; 655 passing tests.
- **2026-12-14** — Phase 2.4.3: introduced `LevelStore = Store<Level>` and a minimal World with independent namespaces under its own NamespaceAuthority. Evolved explicit component fields into a type-erased collection of typed stores (Model C), using `TypeId`, `Any` and private `ErasedComponentStore`. Registration is generic for compiled Rust component types; duplicates do not replace storage. `remove_all` removes an owner's components across registered types, with unspecified inter-store removal order. World exclusively owns the component collection, registers Location at construction, and validates shared registry identity on level insertion. 686 passing tests.
- **2026-12-14** — Phase 2.4.4: adopted the zero-based top-left anchor convention; independently validated existing levels and anchor bounds. Added generic `Registry::try_get` for non-panicking definition lookups while retaining existing `get` semantics, and World definition validation. Renamed `ComponentRegistry` and its module/test files to `ComponentStores` to distinguish runtime stores from immutable content Registry. 701 passing tests.
- **2026-12-14** — Phase 2.4.5: removed Position from the runtime Entity, making Location the only authoritative spatial state. Migrated entity and store tests, consolidating redundant checks (699 tests). Added `World::spawn_entity`, validating definition and location before allocating an ID and attaching Location; `SpawnError` distinguishes invalid placement and identity exhaustion. Tested multiple instances, foreign/unknown levels and unknown definitions, out-of-bounds anchors, and failed requests preserving existing state and identity allocation. 706 passing tests.
- **2026-12-14** — Phase 2.4.6: established generic, read-only `World::get_component<C>` and lazy `query<C>` using the registered type's store and checking live entity membership. Missing or unregistered components produce None/empty results. Added `entities_on_level` and `entities_at_anchor` as composable domain queries; anchors are not complete footprints. Scope, cross-world isolation and consistency tests verify identical coordinates on distinct levels and unchanged component data after failed placement. 724 passing tests.
- **2026-12-14** — Phase 2.4.7: implemented `World::despawn_entity` with generic component cleanup. Removed identities stay retired; unknown, stale and foreign identities cannot remove local objects. Chose Model A for ordinary level removal: reject occupied levels, never implicitly destroy entities. `remove_level` returns the removed Level or `LevelRemoveError`; reinsertion allocates a new identity. Tested independent lifetimes, selective removal and stale references. 735 passing tests.
- **2026-12-14** — Phase 2.4.8.1: added a headless multi-level lifecycle integration test and `assert_placement_invariants`. Verified every live spawned entity has exactly one Location, every stored Location has a live owner and existing level, anchors are in bounds, and generic/spatial queries remain coherent through valid and rejected operations. 736 passing tests.
- **2026-12-14** — Phase 2.4.8.2: reviewed the 445-line `world.rs`; found no functional defect under current placement contracts and left production code unchanged. Modularized the 1,992-line `world/tests/test_world.rs` into `test_world/mod.rs`, shared `fixture.rs`, and 11 focused test files. All 56 original test names and bodies were preserved; the existing Cargo module filter remains valid. Three embedded white-box tests in `world.rs` remain unchanged. Focused regression: **56 passed, 0 failed, 697 filtered out**, in **0.02s**; full regression: **736 passed, 0 failed, 17 filtered out**, in **0.15s**.
- **2026-12-14** — **Phase 2.4 complete (unit regression verified); Milestone A remains in progress.** Reconciled the main roadmap and ECS roadmap with the implemented architecture and deferred scope. World now supports independent levels/entities, authoritative Location components, typed generic component queries, validated spawning, controlled lifetimes, and headless integration. Final examples-compilation and documentation-test results were requested but not separately reported. Next: Phase 2.5 — Entity rendering, beginning with a read-only interface and sprite composition design. Collision, movement, arbitrary runtime component attachment, joins, scheduling and agent controllers remain future work.

- **2026-12-22 — Phase 2.6: Spatial infrastructure.** Added multi-cell solid footprint resolution, checked footprint boundaries, terrain obstruction enumeration, deterministic entity overlap detection, and a sparse bidirectional spatial index. Integrated automatic index synchronization with World entity lifecycle operations. Added read-only placement assessments and absolute/relative movement assessments, separating geometric information from simulation policies. Integrated complete footprint validation into entity spawning and implemented `World::relocate_entity()`, preserving runtime identities and unrelated ECS components while synchronizing authoritative Location components with derived spatial occupancy. Added cross-level relocation, atomicity, lifecycle, differential and consistency regression tests. Spatial regression: **138 passed, 0 failed, 772 filtered out**, in **0.02s**. Final full regression pending verification; projected baseline: 893 passing tests.

- **2026-12-23 — Phase 2.7: Actions complete.** Introduced an independent actions module with numerical `ActionCode` values (0–255), strongly typed `ActionIntent` primitives, namespaced actor-associated `ActionRequest` values, configurable `ActionBinding` records, immutable and deterministic `ActionVocabulary` storage, pure action resolution and explicit resolution errors. Added `ActionRequestBuffer` for batch collection without execution ordering, deduplication or scheduling policies. Verified integration between resolved movement intentions and read-only spatial assessments. Action meanings remain configurable rather than globally hardcoded. Focused action regression: **38 passed, 0 failed, 910 filtered out**, in **0.01s**. Full regression: **931 passed, 0 failed, 17 filtered out**, in **0.17s**.

## 2026-12-25 — Phase 2.8 completed

### Added

- Native and data-driven domain events.
- Shared payload schemas and typed runtime values.
- Recursive typed lists and payload validation.
- Data-driven action definitions and preparation.
- Action outcomes and rule-generated rejection evidence.
- SimulationTick and EventStamp.
- Namespaced EventId and ActionAttemptId.
- EventMetadata and EventEnvelope.
- Multiple causal references through EventCause.
- Append-only EventLog.
- O(1) event lookup by runtime identity.
- Causal parent validation and event cycle prevention.
- End-to-end action and event integration tests.

### Validation

- 1,135 tests passed.
- 0 tests failed.
- 17 legacy tests filtered out.
- Regression duration: 0.18 seconds.

### Deferred

- Actual simulation rule execution.
- Ownership and validation of action attempts.
- Event persistence and retention policies.
- Observation filtering and controller integration.