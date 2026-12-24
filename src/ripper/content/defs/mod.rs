//! Definitions: the in-memory form of each kind of content.
//!
//! A def is plain data, built by the loader after every check has passed.
//! Its id is `<pack>:<name>`, for example `base:enemies/goblin`.
//!
//! Rule: a def's fields are public unless the def has an invariant to protect.
//! TerrainDef has none, so its fields are public. EntityDef must keep its
//! sprite and collision grids the same size, so its fields are private and
//! its constructor checks.

//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

pub mod entity;
pub mod event;
pub mod action;
pub mod sound;
pub mod terrain;
