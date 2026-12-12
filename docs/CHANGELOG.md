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

## 2026-12-11

### Added
- **Sound kind** (third definition kind), added end to end as a test of the
  engine's extensibility:
  - `content`: `SoundDef { id, wave, frequency, duration_ms, volume }`, `Wave`
    (Sine, Square, Triangle), `SoundDefId`, registered in `Registry`.
  - `packs`: `Kind::Sound`, folder `sound/`.
  - `loader`: `kinds/sound/{raw, check, build}`. Rules: frequency 20 to 20000 Hz,
    duration 1 to 10000 ms, volume 0.0 to 1.0, `NaN` and infinity refused.
  - `base` pack: `sound/beep.json`, `sound/click.json`.
- `check_counts` and `validate_defs` in `loader/rules.rs`: one place for every
  rule that needs all the definitions at once.

### Changed
- `Kind::from_folder` simplified to a single `find`.
- Fixed the stale doc test in `world/entity_store.rs` (needs a `NamespaceToken`).

### Learned
- A new kind touches about 12 source files and no other layer.
- The compiler forces: the `Registry` field, the `Kind` match arms.
  Not forced (needs a test): the `Kind::ALL` entry, the `RegistryDefs`
  field, the count check.
- `(a..b)` excludes `b`; `(a..=b)` includes it. `NaN` is never inside a range.

## 2026-12-06 to 2026-12-10

### Added
- `Registry`: one `Table<D>` per kind, `Registered` trait, generic `get`,
  `table` and `id_of`; `Id<D>` with `TerrainDefId` and `EntityDefId` aliases.
- `RegistryDefs` replaces the old `Built` struct in the loader.
- Real entity arm in `loader/dispatch.rs`; `MAX_DEFS_PER_KIND` moved to
  `content`, with a per-kind count check.
- `base` pack (terrains and entities) loaded end to end, with tests.
- `examples/loop_demo.rs`: toy game loop with controllers, possession,
  action spaces, legal actions, events and frames.

### Changed
- `load_content` renamed to `load_registry`; the three viewers now use it.
- Assets moved out of `src` to `assets/packs`.

### Decided
- Turn-based. One timestep is one round, like ARC-AGI-3: one action in,
  1 to N frames out.
- New module `environment`: `step(action) -> observation` and `reset()`.
  One `NamespaceAuthority` per environment; a fresh namespace token per reset.