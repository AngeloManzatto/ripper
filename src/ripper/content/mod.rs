//! Content: what the engine knows about the game's stuff, in memory.
//!
//! Words used across the engine:
//! - Pack: a folder on disk with pack.json and one subfolder per kind of content.
//! - Raw: the shape of a file before any checks (the loader's kinds/<kind>/raw.rs).
//! - Def: a checked, in-memory definition (TerrainDef, EntityDef): plain data.
//! - Table: all defs of one kind, in order, with lookups by name and position.
//! - Id: a typed position in a table (TerrainId, EntityId): one `Id<D>` per kind.
//! - Registry: the tables of every kind. Lookups work the same for every kind.
//!
//! A registry is built once, by the loader, and never changes afterwards.
//! Knows nothing about files, JSON or packs.
//! May use: core. Used by: loader, world, rules, render.
//! Must never use: packs, loader, world, rules or render.
//!
//! Adding a kind: a def in defs/, an id alias in ids.rs, and a `Registered`
//! impl plus a field in registry.rs.

//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

pub mod defs;
pub mod ids;
pub mod sprite;
pub mod table;

mod registry;

pub use registry::{Registry, RegistryDefs};

#[cfg(test)]
pub mod tests;
