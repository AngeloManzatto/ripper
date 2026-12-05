//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::{Path, PathBuf};

use super::super::SUPPORTED_FORMAT_VERSION;
use super::super::check::{check_color, check_format_version, check_glyph, check_name_characters};

//-----------------------------------------------------
// Check format version
//-----------------------------------------------------

#[test]
fn no_format_version_is_fine() {
    let mut errors = Vec::new();

    check_format_version(None, Path::new("pack.json"), &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn the_supported_format_version_is_fine() {
    let mut errors = Vec::new();

    check_format_version(
        Some(SUPPORTED_FORMAT_VERSION),
        Path::new("pack.json"),
        &mut errors,
    );

    assert!(errors.is_empty());
}

#[test]
fn another_format_version_is_an_error_that_shows_it_and_names_the_file() {
    let mut errors = Vec::new();

    check_format_version(
        Some(SUPPORTED_FORMAT_VERSION + 1),
        Path::new("pack.json"),
        &mut errors,
    );

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, PathBuf::from("pack.json"));
    assert!(errors[0].message.contains("format_version 2"));
}

#[test]
fn format_version_zero_is_an_error() {
    let mut errors = Vec::new();

    check_format_version(Some(0), Path::new("pack.json"), &mut errors);

    assert_eq!(errors.len(), 1);
}

//-----------------------------------------------------
// Check name characters
//-----------------------------------------------------

#[test]
fn lowercase_letters_digits_and_underscores_are_accepted() {
    let mut errors = Vec::new();

    check_name_characters("wall", Path::new("x.json"), &mut errors);
    check_name_characters("rock_2", Path::new("x.json"), &mut errors);
    check_name_characters("7", Path::new("x.json"), &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn an_empty_name_is_an_error() {
    let mut errors = Vec::new();

    check_name_characters("", Path::new("x.json"), &mut errors);

    assert_eq!(errors.len(), 1);
}

#[test]
fn a_capital_letter_is_an_error() {
    let mut errors = Vec::new();

    check_name_characters("Wall", Path::new("x.json"), &mut errors);

    assert_eq!(errors.len(), 1);
}

#[test]
fn a_dash_a_space_and_a_symbol_are_errors() {
    let mut errors = Vec::new();

    check_name_characters("big-rock", Path::new("x.json"), &mut errors);
    check_name_characters("big rock", Path::new("x.json"), &mut errors);
    check_name_characters("rock!", Path::new("x.json"), &mut errors);

    assert_eq!(errors.len(), 3);
}

#[test]
fn a_letter_with_an_accent_is_an_error() {
    let mut errors = Vec::new();

    check_name_characters("pedra_ç", Path::new("x.json"), &mut errors);

    assert_eq!(errors.len(), 1);
}

#[test]
fn a_bad_name_is_an_error_that_shows_the_name_and_names_the_file() {
    let mut errors = Vec::new();

    check_name_characters("Wall", Path::new("terrain/Wall.json"), &mut errors);

    assert_eq!(errors[0].path, PathBuf::from("terrain/Wall.json"));
    assert!(errors[0].message.contains("Wall"));
}

//-----------------------------------------------------
// Check glyph
//-----------------------------------------------------

#[test]
fn no_glyph_is_fine() {
    let mut errors = Vec::new();

    check_glyph(&None, Path::new("wall.json"), &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn one_visible_character_is_accepted() {
    let mut errors = Vec::new();

    check_glyph(
        &Some(String::from("#")),
        Path::new("wall.json"),
        &mut errors,
    );
    check_glyph(
        &Some(String::from("é")),
        Path::new("wall.json"),
        &mut errors,
    );
    check_glyph(
        &Some(String::from("😀")),
        Path::new("wall.json"),
        &mut errors,
    );

    assert!(errors.is_empty());
}

#[test]
fn an_empty_glyph_is_an_error() {
    let mut errors = Vec::new();

    check_glyph(&Some(String::new()), Path::new("wall.json"), &mut errors);

    assert_eq!(errors.len(), 1);
}

#[test]
fn two_characters_are_an_error() {
    let mut errors = Vec::new();

    check_glyph(
        &Some(String::from("ab")),
        Path::new("wall.json"),
        &mut errors,
    );

    assert_eq!(errors.len(), 1);
}

#[test]
fn a_space_a_tab_and_a_newline_are_errors() {
    let mut errors = Vec::new();

    check_glyph(
        &Some(String::from(" ")),
        Path::new("wall.json"),
        &mut errors,
    );
    check_glyph(
        &Some(String::from("\t")),
        Path::new("wall.json"),
        &mut errors,
    );
    check_glyph(
        &Some(String::from("\n")),
        Path::new("wall.json"),
        &mut errors,
    );

    assert_eq!(errors.len(), 3);
}

#[test]
fn a_bad_glyph_is_an_error_that_names_the_file() {
    let mut errors = Vec::new();

    check_glyph(
        &Some(String::from("ab")),
        Path::new("terrain/wall.json"),
        &mut errors,
    );

    assert_eq!(errors[0].path, PathBuf::from("terrain/wall.json"));
    assert!(errors[0].message.contains("glyph"));
}

//-----------------------------------------------------
// Check color
//-----------------------------------------------------

#[test]
fn a_hex_color_is_accepted() {
    let mut errors = Vec::new();

    check_color("fg_color", "#c8c8c8", Path::new("wall.json"), &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn a_color_without_the_hash_is_an_error() {
    let mut errors = Vec::new();

    check_color("fg_color", "c8c8c8", Path::new("wall.json"), &mut errors);

    assert_eq!(errors.len(), 1);
}

#[test]
fn a_color_that_is_too_short_is_an_error() {
    let mut errors = Vec::new();

    check_color("fg_color", "#fff", Path::new("wall.json"), &mut errors);

    assert_eq!(errors.len(), 1);
}

#[test]
fn a_color_with_letters_outside_hex_is_an_error() {
    let mut errors = Vec::new();

    check_color("fg_color", "#gggggg", Path::new("wall.json"), &mut errors);

    assert_eq!(errors.len(), 1);
}

#[test]
fn an_empty_color_is_an_error() {
    let mut errors = Vec::new();

    check_color("bg_color", "", Path::new("wall.json"), &mut errors);

    assert_eq!(errors.len(), 1);
}

#[test]
fn a_bad_color_is_an_error_that_names_the_field_the_value_and_the_file() {
    let mut errors = Vec::new();

    check_color(
        "bg_color",
        "red",
        Path::new("terrain/wall.json"),
        &mut errors,
    );

    assert_eq!(errors[0].path, PathBuf::from("terrain/wall.json"));
    assert!(errors[0].message.contains("bg_color"));
    assert!(errors[0].message.contains("red"));
}

//-----------------------------------------------------
// Errors accumulate
//-----------------------------------------------------

#[test]
fn checks_add_to_the_list_and_keep_what_was_there() {
    let mut errors = Vec::new();

    check_name_characters("Bad", Path::new("x.json"), &mut errors);
    check_name_characters("good", Path::new("x.json"), &mut errors);
    check_color("fg_color", "nope", Path::new("x.json"), &mut errors);

    assert_eq!(errors.len(), 2);
}
