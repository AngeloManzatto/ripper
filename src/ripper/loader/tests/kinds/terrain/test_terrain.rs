//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::{Path, PathBuf};

use crate::ripper::core::color::Color;
use crate::ripper::core::error::FileError;

use super::super::super::super::kinds::terrain::build::build_terrain;
use super::super::super::fixture::{EMPTY, WALL};

//-----------------------------------------------------
// Build terrain
//-----------------------------------------------------

#[test]
fn a_complete_terrain_file_is_built() {
    let mut errors = Vec::new();

    let def = build_terrain(
        WALL,
        String::from("base:wall"),
        Path::new("wall.json"),
        &mut errors,
    )
    .unwrap();

    assert!(errors.is_empty());
    assert_eq!(def.id, "base:wall");
    assert_eq!(def.glyph, Some('#'));
    assert_eq!(def.fg_color, Color::from_hex("#c8c8c8").unwrap());
    assert_eq!(def.bg_color, Color::from_hex("#303030").unwrap());
    assert!(!def.walkable);
    assert!(!def.transparent);
}

#[test]
fn the_glyph_can_be_left_out() {
    let mut errors = Vec::new();
    let text =
        r##"{"fg_color":"#ffffff","bg_color":"#000000","walkable":true,"transparent":true}"##;

    let def = build_terrain(
        text,
        String::from("base:fog"),
        Path::new("fog.json"),
        &mut errors,
    )
    .unwrap();

    assert!(errors.is_empty());
    assert_eq!(def.glyph, None);
}

#[test]
fn a_bad_color_gives_no_terrain_and_one_error_that_names_the_file() {
    let mut errors = Vec::new();
    let text = r##"{"glyph":"#","fg_color":"red","bg_color":"#303030","walkable":false,"transparent":false}"##;

    let def = build_terrain(
        text,
        String::from("base:wall"),
        Path::new("wall.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, PathBuf::from("wall.json"));
    assert!(errors[0].message.contains("fg_color"));
}

//-----------------------------------------------------
// Build terrain: the checks
//-----------------------------------------------------

#[test]
fn a_bad_glyph_gives_no_terrain_and_one_error_that_names_it() {
    let mut errors = Vec::new();
    let text = r##"{"glyph":"ab","fg_color":"#c8c8c8","bg_color":"#303030","walkable":false,"transparent":false}"##;

    let def = build_terrain(
        text,
        String::from("base:wall"),
        Path::new("wall.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("glyph"));
}

#[test]
fn a_bad_background_color_names_the_field() {
    let mut errors = Vec::new();
    let text = r##"{"glyph":"#","fg_color":"#c8c8c8","bg_color":"blue","walkable":false,"transparent":false}"##;

    let def = build_terrain(
        text,
        String::from("base:wall"),
        Path::new("wall.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("bg_color"));
}

#[test]
fn an_unsupported_format_version_gives_no_terrain() {
    let mut errors = Vec::new();
    let text = r##"{"format_version":2,"glyph":"#","fg_color":"#c8c8c8","bg_color":"#303030","walkable":false,"transparent":false}"##;

    let def = build_terrain(
        text,
        String::from("base:wall"),
        Path::new("wall.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("format_version"));
}

#[test]
fn every_problem_in_one_file_is_reported_together() {
    let mut errors = Vec::new();
    let text = r##"{"format_version":2,"glyph":"ab","fg_color":"red","bg_color":"blue","walkable":false,"transparent":false}"##;

    let def = build_terrain(
        text,
        String::from("base:wall"),
        Path::new("wall.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 4);
}

//-----------------------------------------------------
// Build terrain: what is kept
//-----------------------------------------------------

#[test]
fn the_id_is_stored_exactly_as_given() {
    let mut errors = Vec::new();

    let def = build_terrain(
        WALL,
        String::from("base:ground/rock"),
        Path::new("rock.json"),
        &mut errors,
    )
    .unwrap();

    assert_eq!(def.id, "base:ground/rock");
}

#[test]
fn a_walkable_transparent_terrain_keeps_both_flags() {
    let mut errors = Vec::new();

    let def = build_terrain(
        EMPTY,
        String::from("base:empty"),
        Path::new("empty.json"),
        &mut errors,
    )
    .unwrap();

    assert_eq!(def.glyph, Some('.'));
    assert!(def.walkable);
    assert!(def.transparent);
}

#[test]
fn a_glyph_with_an_accent_is_kept_whole() {
    let mut errors = Vec::new();
    let text = r##"{"glyph":"é","fg_color":"#ffffff","bg_color":"#000000","walkable":true,"transparent":true}"##;

    let def = build_terrain(
        text,
        String::from("base:accent"),
        Path::new("accent.json"),
        &mut errors,
    )
    .unwrap();

    assert_eq!(def.glyph, Some('é'));
}

#[test]
fn the_optional_fields_are_accepted_when_present() {
    let mut errors = Vec::new();
    let text = r##"{"format_version":1,"description":"A wall.","glyph":"#","fg_color":"#c8c8c8","bg_color":"#303030","walkable":false,"transparent":false}"##;

    let def = build_terrain(
        text,
        String::from("base:wall"),
        Path::new("wall.json"),
        &mut errors,
    );

    assert!(def.is_some());
    assert!(errors.is_empty());
}

#[test]
fn errors_from_other_files_do_not_stop_a_good_file() {
    let mut errors = vec![FileError::new(
        PathBuf::from("other.json"),
        String::from("an earlier problem"),
    )];

    let def = build_terrain(
        WALL,
        String::from("base:wall"),
        Path::new("wall.json"),
        &mut errors,
    );

    assert!(def.is_some());
    assert_eq!(errors.len(), 1);
}

//-----------------------------------------------------
// Error accumulation
//-----------------------------------------------------

#[test]
fn valid_terrain_builds_with_preexisting_errors() {
    let text = r##"{
        "glyph": ".",
        "fg_color": "#404040",
        "bg_color": "#101010",
        "walkable": true,
        "transparent": true
    }"##;

    let mut errors = vec![FileError::new(
        Path::new("previous.json").to_path_buf(),
        format!("previous definition error"),
    )];

    let previous_errors = errors.clone();

    let def = build_terrain(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_some());
    assert_eq!(errors, previous_errors);
}
