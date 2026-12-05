//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use serde::Deserialize;
use std::collections::BTreeMap;

//-----------------------------------------------------
// Constants
//-----------------------------------------------------

/// In `rows`: an empty cell. In `collision`: a passable cell.
pub const EMPTY_CELL: char = '.';

/// In `collision`: a solid cell.
pub const SOLID_CELL: char = 'x';

//-----------------------------------------------------
// Entity Raw
//-----------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityRaw {
    pub format_version: Option<u32>,
    pub description: Option<String>,
    pub render: RenderRaw,
    pub collision: Option<Vec<String>>,
}

//-----------------------------------------------------
// Render Raw
//-----------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenderRaw {
    pub layer: u8,
    pub palette: BTreeMap<String, PaletteEntryRaw>,
    pub rows: Vec<String>,
}

//-----------------------------------------------------
// Palette Entry Raw
//-----------------------------------------------------

// A palette entry is either a plain colour ("#f0c8a0") or a full cell.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum PaletteEntryRaw {
    Solid(String),
    Cell(CellRaw),
}

//-----------------------------------------------------
// Cell Raw
//-----------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CellRaw {
    pub glyph: String,
    pub fg_color: String,
    pub bg_color: Option<String>,
}
