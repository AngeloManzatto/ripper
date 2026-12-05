//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::color::Color;

use super::super::table::Named;

//-----------------------------------------------------
// Terrain Def
//-----------------------------------------------------

/// A kind of ground: how it looks and how it behaves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrainDef {
    /// `<pack>:<name>`, for example `base:wall`.
    pub id: String,
    /// The character that writes this terrain in a text layout. `None` means
    /// it cannot be written in text.
    pub glyph: Option<char>,
    pub fg_color: Color,
    pub bg_color: Color,
    /// Whether things can stand on it.
    pub walkable: bool,
    /// Whether sight passes through it.
    pub transparent: bool,
}

//-----------------------------------------------------
// Terrain Impl
//-----------------------------------------------------

impl Named for TerrainDef {
    fn name(&self) -> &str {
        &self.id
    }
}
