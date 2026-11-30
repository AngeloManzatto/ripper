//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::color::Color;

use super::table::Named;

//-----------------------------------------------------
// Terrain Def
//-----------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrainDef {
    pub id: String,
    pub glyph: Option<char>,
    pub fg_color: Color,
    pub bg_color: Color,
    pub walkable: bool,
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
