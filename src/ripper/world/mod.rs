//! World: a level in memory, built from text and the content.
//!
//! May use: core, content. Must never use: packs (only startup code does).

//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

pub mod ids;
pub mod entity;
pub mod entity_store;
pub mod layout;
pub mod level;
pub mod components;

#[cfg(test)]
pub mod tests;
