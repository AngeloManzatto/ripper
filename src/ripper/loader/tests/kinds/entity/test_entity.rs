//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::{Path, PathBuf};

use crate::ripper::core::file::parse_json;

use super::super::super::fixture::{GOBLIN, PLAYER};

use super::super::super::super::kinds::entity::build::build_entity;
use super::super::super::super::kinds::entity::raw::{EntityRaw, PaletteEntryRaw};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn parse(text: &str) -> Result<EntityRaw, crate::ripper::core::error::FileError> {
    parse_json::<EntityRaw>(text, Path::new("x.json"))
}

fn with_layer(layer: u32) -> String {
    format!(r##"{{"render":{{"layer":{layer},"palette":{{"a":"#ffffff"}},"rows":["a"]}}}}"##)
}

//-----------------------------------------------------
// What is accepted
//-----------------------------------------------------

#[test]
fn the_goblin_file_has_the_expected_shape() {
    let raw = parse(GOBLIN).unwrap();

    assert_eq!(raw.render.layer, 1);
    assert_eq!(raw.render.rows, vec!["g"]);
    assert_eq!(raw.render.palette.len(), 1);
    assert_eq!(raw.collision, Some(vec![String::from("x")]));
}

#[test]
fn the_player_file_has_the_expected_shape() {
    let raw = parse(PLAYER).unwrap();

    assert_eq!(raw.render.rows, vec!["ss", "bl"]);
    assert_eq!(raw.render.palette.len(), 3);
    assert_eq!(
        raw.collision,
        Some(vec![String::from(".."), String::from("xx")])
    );
}

#[test]
fn a_plain_colour_is_a_solid_palette_entry() {
    let raw = parse(PLAYER).unwrap();

    assert!(matches!(
        raw.render.palette.get("s"),
        Some(PaletteEntryRaw::Solid(colour)) if colour == "#f0c8a0"
    ));
}

#[test]
fn an_object_is_a_cell_palette_entry() {
    let raw = parse(GOBLIN).unwrap();

    match raw.render.palette.get("g") {
        Some(PaletteEntryRaw::Cell(cell)) => {
            assert_eq!(cell.glyph, "g");
            assert_eq!(cell.fg_color, "#6edc6e");
            assert_eq!(cell.bg_color, None);
        }
        other => panic!("expected a cell, got {other:?}"),
    }
}

#[test]
fn a_cell_can_have_a_background_colour() {
    let text = r##"{"render":{"layer":0,"palette":{"a":{"glyph":"a","fg_color":"#ffffff","bg_color":"#000000"}},"rows":["a"]}}"##;

    let raw = parse(text).unwrap();

    match raw.render.palette.get("a") {
        Some(PaletteEntryRaw::Cell(cell)) => {
            assert_eq!(cell.bg_color, Some(String::from("#000000")));
        }
        other => panic!("expected a cell, got {other:?}"),
    }
}

#[test]
fn collision_can_be_left_out() {
    let text = r##"{"render":{"layer":0,"palette":{"a":"#ffffff"},"rows":["a"]}}"##;

    let raw = parse(text).unwrap();

    assert_eq!(raw.collision, None);
}

#[test]
fn the_optional_fields_are_accepted_when_present() {
    let text = r##"{"format_version":1,"description":"A tree.","render":{"layer":0,"palette":{"a":"#ffffff"},"rows":["a"]}}"##;

    let raw = parse(text).unwrap();

    assert_eq!(raw.format_version, Some(1));
    assert_eq!(raw.description, Some(String::from("A tree.")));
}

//-----------------------------------------------------
// What is refused
//-----------------------------------------------------

#[test]
fn a_missing_render_is_an_error_that_names_it() {
    let error = parse(r#"{"collision":["x"]}"#).unwrap_err();

    assert!(error.message.contains("render"));
}

#[test]
fn missing_rows_are_an_error_that_names_them() {
    let error = parse(r##"{"render":{"layer":0,"palette":{"a":"#ffffff"}}}"##).unwrap_err();

    assert!(error.message.contains("rows"));
}

#[test]
fn an_unknown_field_in_the_entity_is_an_error_that_names_it() {
    let text = r##"{"colour":"red","render":{"layer":0,"palette":{"a":"#ffffff"},"rows":["a"]}}"##;

    let error = parse(text).unwrap_err();

    assert!(error.message.contains("colour"));
}

#[test]
fn an_unknown_field_in_the_render_is_an_error_that_names_it() {
    let text = r##"{"render":{"layer":0,"zoom":2,"palette":{"a":"#ffffff"},"rows":["a"]}}"##;

    let error = parse(text).unwrap_err();

    assert!(error.message.contains("zoom"));
}

#[test]
fn a_layer_that_does_not_fit_a_u8_is_an_error() {
    let too_big = r##"{"render":{"layer":300,"palette":{"a":"#ffffff"},"rows":["a"]}}"##;
    let negative = r##"{"render":{"layer":-1,"palette":{"a":"#ffffff"},"rows":["a"]}}"##;

    assert!(parse(too_big).is_err());
    assert!(parse(negative).is_err());
}

#[test]
fn a_palette_entry_that_is_a_number_is_an_error() {
    let text = r##"{"render":{"layer":0,"palette":{"a":5},"rows":["a"]}}"##;

    assert!(parse(text).is_err());
}

#[test]
fn a_cell_without_a_foreground_colour_is_an_error() {
    let text = r##"{"render":{"layer":0,"palette":{"a":{"glyph":"a"}},"rows":["a"]}}"##;

    assert!(parse(text).is_err());
}

#[test]
fn a_cell_with_an_unknown_field_is_an_error() {
    let text = r##"{"render":{"layer":0,"palette":{"a":{"glyph":"a","fg_color":"#ffffff","bold":true}},"rows":["a"]}}"##;

    assert!(parse(text).is_err());
}

#[test]
fn rows_must_be_a_list_of_text() {
    let text = r##"{"render":{"layer":0,"palette":{"a":"#ffffff"},"rows":"a"}}"##;

    assert!(parse(text).is_err());
}

//-----------------------------------------------------
// The text itself
//-----------------------------------------------------

#[test]
fn text_that_is_not_json_gives_no_entity_and_one_error_that_names_the_file() {
    let mut errors = Vec::new();

    let def = build_entity(
        "not json",
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, PathBuf::from("tree.json"));
    assert!(errors[0].message.contains("invalid definition"));
}

#[test]
fn a_missing_render_gives_no_entity_and_names_the_field() {
    let mut errors = Vec::new();

    let def = build_entity(
        r#"{"collision":["x"]}"#,
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("render"));
}

//-----------------------------------------------------
// Format version
//-----------------------------------------------------

#[test]
fn an_unsupported_format_version_gives_no_entity() {
    let mut errors = Vec::new();
    let text =
        r##"{"format_version":2,"render":{"layer":0,"palette":{"a":"#ffffff"},"rows":["a"]}}"##;

    let def = build_entity(
        text,
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("format_version"));
}

//-----------------------------------------------------
// Layer
//-----------------------------------------------------

#[test]
fn a_layer_above_the_highest_is_an_error_that_names_it() {
    let mut errors = Vec::new();

    let def = build_entity(
        &with_layer(3),
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("layer 3"));
}

#[test]
fn the_largest_possible_layer_is_an_error() {
    let mut errors = Vec::new();

    let def = build_entity(
        &with_layer(255),
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
}

#[test]
fn a_bad_layer_and_a_bad_version_are_both_reported() {
    let mut errors = Vec::new();
    let text =
        r##"{"format_version":2,"render":{"layer":9,"palette":{"a":"#ffffff"},"rows":["a"]}}"##;

    let def = build_entity(
        text,
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 2);
}

//-----------------------------------------------------
// Rows
//-----------------------------------------------------

fn with_rows(rows: &str, layer: u32) -> String {
    let palette = r##"{"a":"#ffffff","b":"#ffffff","c":"#ffffff","é":"#ffffff"}"##;
    format!(r##"{{"render":{{"layer":{layer},"palette":{palette},"rows":{rows}}}}}"##)
}

#[test]
fn no_rows_is_an_error() {
    let mut errors = Vec::new();

    let def = build_entity(
        &with_rows("[]", 0),
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("rows"));
}

#[test]
fn an_empty_first_row_is_an_error() {
    let mut errors = Vec::new();

    let def = build_entity(
        &with_rows(r#"[""]"#, 0),
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("row 1 is empty"));
}

#[test]
fn a_row_of_another_width_is_an_error_that_names_the_row() {
    let mut errors = Vec::new();

    let def = build_entity(
        &with_rows(r#"["ab","a"]"#, 0),
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("row 2"));
}

#[test]
fn every_row_of_the_wrong_width_is_reported() {
    let mut errors = Vec::new();

    let def = build_entity(
        &with_rows(r#"["ab","a","abc"]"#, 0),
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 2);
}

#[test]
fn width_is_counted_in_characters_not_bytes() {
    let mut errors = Vec::new();

    // "é" is two bytes but one character, so the rows are the same width.
    // The bad layer makes the build stop with a single error that is not about the rows.
    let def = build_entity(
        &with_rows(r#"["é","a"]"#, 9),
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("layer"));
}

#[test]
fn bad_rows_and_a_bad_layer_are_both_reported() {
    let mut errors = Vec::new();

    let def = build_entity(
        &with_rows("[]", 9),
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 2);
}

//-----------------------------------------------------
// Palette
//-----------------------------------------------------

fn with_palette(palette: &str) -> String {
    format!(r##"{{"render":{{"layer":0,"palette":{palette},"rows":["."]}}}}"##)
}

fn build_with_palette(
    palette: &str,
) -> (
    Option<crate::ripper::content::defs::entity::EntityDef>,
    Vec<crate::ripper::core::error::FileError>,
) {
    let mut errors = Vec::new();
    let def = build_entity(
        &with_palette(palette),
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );
    (def, errors)
}

#[test]
fn a_palette_key_of_two_characters_is_an_error() {
    let (def, errors) = build_with_palette(r##"{"ab":"#ffffff"}"##);

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("exactly one character"));
}

#[test]
fn an_empty_palette_key_is_an_error() {
    let (def, errors) = build_with_palette(r##"{"":"#ffffff"}"##);

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
}

#[test]
fn a_blank_palette_key_is_an_error() {
    let (def, errors) = build_with_palette(r##"{" ":"#ffffff"}"##);

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("visible"));
}

#[test]
fn the_dot_cannot_be_a_palette_key() {
    let (def, errors) = build_with_palette(r##"{".":"#ffffff"}"##);

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("empty cell"));
}

#[test]
fn a_bad_plain_colour_names_the_palette_key_and_the_value() {
    let (def, errors) = build_with_palette(r##"{"a":"red"}"##);

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("palette `a`"));
    assert!(errors[0].message.contains("red"));
}

#[test]
fn a_bad_foreground_colour_in_a_cell_names_the_field() {
    let (def, errors) = build_with_palette(r##"{"a":{"glyph":"a","fg_color":"red"}}"##);

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("palette `a` fg_color"));
}

#[test]
fn a_bad_background_colour_in_a_cell_names_the_field() {
    let (def, errors) =
        build_with_palette(r##"{"a":{"glyph":"a","fg_color":"#ffffff","bg_color":"blue"}}"##);

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("palette `a` bg_color"));
}

#[test]
fn a_glyph_of_two_characters_in_a_cell_is_an_error() {
    let (def, errors) = build_with_palette(r##"{"a":{"glyph":"ab","fg_color":"#ffffff"}}"##);

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("glyph"));
}

#[test]
fn every_bad_palette_entry_is_reported() {
    let (def, errors) = build_with_palette(r##"{"a":"red","b":"blue"}"##);

    assert!(def.is_none());
    assert_eq!(errors.len(), 2);
}

#[test]
fn a_bad_key_and_a_bad_colour_in_one_entry_are_both_reported() {
    let (def, errors) = build_with_palette(r##"{"ab":"red"}"##);

    assert!(def.is_none());
    assert_eq!(errors.len(), 2);
}

#[test]
fn a_good_palette_adds_no_errors() {
    let mut errors = Vec::new();
    // The bad layer stops the build with a single error that is not about the palette.
    let text = r##"{"render":{"layer":9,"palette":{"a":"#ffffff","b":{"glyph":"b","fg_color":"#000000","bg_color":"#111111"}},"rows":["a"]}}"##;

    let def = build_entity(
        text,
        String::from("base:tree"),
        Path::new("tree.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("layer"));
}

//-----------------------------------------------------
// Missing palette entries
//-----------------------------------------------------

#[test]
fn a_missing_palette_entry_is_an_error() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["ab"]
        }
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "row 1, column 2: `b` is not in the palette"
    );
}

#[test]
fn a_repeated_missing_palette_entry_is_reported_once() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["abb", "bab"]
        }
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "row 1, column 2: `b` is not in the palette"
    );
}

#[test]
fn distinct_missing_palette_entries_are_reported() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["abb.", "cac."]
        }
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 2);

    assert_eq!(
        errors[0].message,
        "row 1, column 2: `b` is not in the palette"
    );

    assert_eq!(
        errors[1].message,
        "row 2, column 1: `c` is not in the palette"
    );
}

#[test]
fn empty_cells_do_not_require_palette_entries() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["a.", ".a"]
        }
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_some());
    assert!(errors.is_empty());
}

#[test]
fn an_entirely_empty_sprite_accepts_an_empty_palette() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {},
            "rows": ["..", ".."]
        }
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_some());
    assert!(errors.is_empty());
}

//-----------------------------------------------------
// Collision mask dimensions
//-----------------------------------------------------

#[test]
fn collision_with_too_few_rows_is_an_error() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["aa", "aa"]
        },
        "collision": ["xx"]
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "collision has 1 rows, but render.rows has 2"
    );
}

#[test]
fn collision_with_too_many_rows_is_an_error() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["aa", "aa"]
        },
        "collision": ["xx", "xx", "xx"]
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "collision has 3 rows, but render.rows has 2"
    );
}

#[test]
fn collision_with_a_short_row_is_an_error() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["aa", "aa"]
        },
        "collision": ["xx", "x"]
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "collision row 2 is 1 wide, but the sprite is 2 wide"
    );
}

#[test]
fn collision_with_a_long_row_is_an_error() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["aa", "aa"]
        },
        "collision": ["xxx", "xx"]
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "collision row 1 is 3 wide, but the sprite is 2 wide"
    );
}

#[test]
fn collision_reports_all_incorrect_row_widths() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["aa", "aa"]
        },
        "collision": ["x", "xxx"]
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 2);

    assert_eq!(
        errors[0].message,
        "collision row 1 is 1 wide, but the sprite is 2 wide"
    );

    assert_eq!(
        errors[1].message,
        "collision row 2 is 3 wide, but the sprite is 2 wide"
    );
}

#[test]
fn explicitly_empty_collision_is_an_error() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["aa", "aa"]
        },
        "collision": []
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "collision has 0 rows, but render.rows has 2"
    );
}

//-----------------------------------------------------
// Invalid collision characters
//-----------------------------------------------------

#[test]
fn invalid_collision_character_is_an_error() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["aa"]
        },
        "collision": ["x?"]
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "collision row 1, column 2: `?` must be `x` or `.`"
    );
}

#[test]
fn repeated_invalid_collision_character_is_reported_once() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["aaa", "aaa"]
        },
        "collision": ["x??", "?x?"]
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "collision row 1, column 2: `?` must be `x` or `.`"
    );
}

#[test]
fn distinct_invalid_collision_characters_are_reported() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["aaaa", "aaaa"]
        },
        "collision": ["xaa.", "bxb."]
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 2);

    assert_eq!(
        errors[0].message,
        "collision row 1, column 2: `a` must be `x` or `.`"
    );

    assert_eq!(
        errors[1].message,
        "collision row 2, column 1: `b` must be `x` or `.`"
    );
}

#[test]
fn uppercase_collision_character_is_an_error() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["aa"]
        },
        "collision": ["xX"]
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "collision row 1, column 2: `X` must be `x` or `.`"
    );
}

#[test]
fn whitespace_collision_character_is_an_error() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["aa"]
        },
        "collision": ["x "]
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "collision row 1, column 2: ` ` must be `x` or `.`"
    );
}

#[test]
fn collision_reports_dimension_and_character_errors() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["aa"]
        },
        "collision": ["xx?"]
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 2);

    assert_eq!(
        errors[0].message,
        "collision row 1 is 3 wide, but the sprite is 2 wide"
    );

    assert_eq!(
        errors[1].message,
        "collision row 1, column 3: `?` must be `x` or `.`"
    );
}
