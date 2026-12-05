//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::defs::terrain::TerrainDef;
use super::super::table::Named;

use crate::ripper::core::color::Color;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn terrain(id: &str, glyph: Option<char>) -> TerrainDef {
    TerrainDef {
        id: String::from(id),
        glyph,
        fg_color: Color::new(1, 2, 3),
        bg_color: Color::new(4, 5, 6),
        walkable: true,
        transparent: false,
    }
}

//-----------------------------------------------------
// Terrain def
//-----------------------------------------------------

#[test]
fn a_terrain_is_named_by_its_id() {
    assert_eq!(terrain("base:wall", None).name(), "base:wall");
}

#[test]
fn a_cloned_terrain_is_equal_to_the_original() {
    let wall = terrain("base:wall", Some('#'));

    let copy = wall.clone();

    assert_eq!(wall, copy);
}

#[test]
fn terrains_differ_when_any_field_differs() {
    let wall = terrain("base:wall", Some('#'));

    let mut other_glyph = wall.clone();
    other_glyph.glyph = Some('%');
    let mut other_walkable = wall.clone();
    other_walkable.walkable = false;

    assert_ne!(wall, other_glyph);
    assert_ne!(wall, other_walkable);
}
