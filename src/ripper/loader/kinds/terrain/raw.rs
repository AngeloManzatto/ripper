//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use serde::Deserialize;

//-----------------------------------------------------
// Terrain Raw
//-----------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerrainRaw {
    pub format_version: Option<u32>,
    pub description: Option<String>,
    pub glyph: Option<String>,
    pub fg_color: String,
    pub bg_color: String,
    pub walkable: bool,
    pub transparent: bool,
}
