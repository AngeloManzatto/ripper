//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::{Path, PathBuf};

use crate::ripper::content::defs::terrain::TerrainDef;
use crate::ripper::core::color::Color;

use crate::ripper::content::ids::MAX_DEFS_PER_KIND;

use super::super::rules::{check_count, validate_unique_glyphs};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn terrain(id: &str, glyph: Option<char>) -> TerrainDef {
    TerrainDef {
        id: String::from(id),
        glyph,
        fg_color: Color::from_hex("#ffffff").unwrap(),
        bg_color: Color::from_hex("#000000").unwrap(),
        walkable: true,
        transparent: true,
    }
}

//-----------------------------------------------------
// Validate unique glyphs
//-----------------------------------------------------

#[test]
fn different_glyphs_are_fine() {
    let mut errors = Vec::new();
    let terrains = vec![
        terrain("base:wall", Some('#')),
        terrain("base:empty", Some('.')),
    ];

    validate_unique_glyphs(&terrains, Path::new("packs"), &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn the_same_glyph_twice_is_one_error_that_names_both_terrains() {
    let mut errors = Vec::new();
    let terrains = vec![
        terrain("base:wall", Some('#')),
        terrain("ice:rock", Some('#')),
    ];

    validate_unique_glyphs(&terrains, Path::new("packs"), &mut errors);

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, PathBuf::from("packs"));
    assert!(errors[0].message.contains("base:wall"));
    assert!(errors[0].message.contains("ice:rock"));
}

#[test]
fn terrains_without_a_glyph_never_conflict() {
    let mut errors = Vec::new();
    let terrains = vec![terrain("base:a", None), terrain("base:b", None)];

    validate_unique_glyphs(&terrains, Path::new("packs"), &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn three_terrains_sharing_a_glyph_give_two_errors() {
    let mut errors = Vec::new();
    let terrains = vec![
        terrain("base:a", Some('#')),
        terrain("base:b", Some('#')),
        terrain("base:c", Some('#')),
    ];

    validate_unique_glyphs(&terrains, Path::new("packs"), &mut errors);

    assert_eq!(errors.len(), 2);
}

#[test]
fn no_terrains_are_fine() {
    let mut errors = Vec::new();

    validate_unique_glyphs(&[], Path::new("packs"), &mut errors);

    assert!(errors.is_empty());
}

//-----------------------------------------------------
// Check count
//-----------------------------------------------------

#[test]
fn up_to_the_limit_is_fine() {
    let mut errors = Vec::new();

    check_count("terrain", 0, Path::new("packs"), &mut errors);
    check_count("terrain", MAX_DEFS_PER_KIND, Path::new("packs"), &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn over_the_limit_is_an_error_that_shows_the_count() {
    let mut errors = Vec::new();

    check_count("terrain", MAX_DEFS_PER_KIND + 1, Path::new("packs"), &mut errors);

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, PathBuf::from("packs"));
    assert!(errors[0].message.contains(&(MAX_DEFS_PER_KIND + 1).to_string()));
}

#[test]
fn the_error_names_the_kind_that_is_over() {
    let mut errors = Vec::new();

    check_count("entity", MAX_DEFS_PER_KIND + 1, Path::new("packs"), &mut errors);

    assert!(errors[0].message.contains("entity"));
}