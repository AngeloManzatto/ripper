//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::sprite::SpriteCell;
use crate::ripper::content::table::Named;

use crate::ripper::core::color::Color;
use crate::ripper::core::error::FileError;
use crate::ripper::core::position::Position;

use super::super::super::super::kinds::entity::build::build_entity;
use super::super::super::fixture::{GOBLIN, PLAYER};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn color(hex: &str) -> Color {
    Color::from_hex(hex).unwrap()
}

fn build(text: &str) -> EntityDef {
    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:thing"),
        Path::new("thing.json"),
        &mut errors,
    );

    assert!(errors.is_empty());
    def.unwrap()
}

fn block(hex: &str) -> SpriteCell {
    SpriteCell {
        glyph: Some(' '),
        fg_color: None,
        bg_color: Some(color(hex)),
    }
}

//-----------------------------------------------------
// The sample files
//-----------------------------------------------------

#[test]
fn the_goblin_is_built() {
    let def = build(GOBLIN);

    assert_eq!(def.name(), "base:thing");
    assert_eq!(def.layer(), 1);
    assert_eq!(def.sprite().width(), 1);
    assert_eq!(def.sprite().height(), 1);
    assert_eq!(
        def.sprite().get(Position::new(0, 0)),
        Some(&SpriteCell {
            glyph: Some('g'),
            fg_color: Some(color("#6edc6e")),
            bg_color: None
        })
    );
    assert_eq!(def.collision().get(Position::new(0, 0)), Some(&true));
}

#[test]
fn the_player_is_built() {
    let def = build(PLAYER);

    assert_eq!(def.sprite().width(), 2);
    assert_eq!(def.sprite().height(), 2);

    assert_eq!(
        def.sprite().get(Position::new(0, 0)),
        Some(&block("#f0c8a0"))
    );
    assert_eq!(
        def.sprite().get(Position::new(0, 1)),
        Some(&block("#f0c8a0"))
    );
    assert_eq!(
        def.sprite().get(Position::new(1, 0)),
        Some(&block("#3a6fd8"))
    );
    assert_eq!(
        def.sprite().get(Position::new(1, 1)),
        Some(&block("#2a4a99"))
    );

    assert_eq!(def.collision().get(Position::new(0, 0)), Some(&false));
    assert_eq!(def.collision().get(Position::new(0, 1)), Some(&false));
    assert_eq!(def.collision().get(Position::new(1, 0)), Some(&true));
    assert_eq!(def.collision().get(Position::new(1, 1)), Some(&true));
}

//-----------------------------------------------------
// The sprite
//-----------------------------------------------------

#[test]
fn the_first_index_is_the_row_and_the_second_the_column() {
    let text = r##"{"render":
        {"layer":0,"palette":
            {
                "a":"#010101","b":"#020202","c":"#030303","d":"#040404"},
                "rows":["ab","cd"]
            }
        }"##;

    let def = build(text);

    assert_eq!(
        def.sprite().get(Position::new(0, 1)),
        Some(&block("#020202"))
    );
    assert_eq!(
        def.sprite().get(Position::new(1, 0)),
        Some(&block("#030303"))
    );
}

#[test]
fn a_dot_is_an_empty_cell() {
    let text = r##"{"render":{"layer":0,"palette":{"a":"#ffffff"},"rows":[".a"]}}"##;

    let def = build(text);

    assert_eq!(
        def.sprite().get(Position::new(0, 0)),
        Some(&SpriteCell::default())
    );
    assert_eq!(
        def.sprite().get(Position::new(0, 1)),
        Some(&block("#ffffff"))
    );
}

#[test]
fn a_cell_keeps_its_glyph_and_both_colours() {
    let text = r##"{"render":{"layer":0,"palette":{"a":{"glyph":"@","fg_color":"#ffffff","bg_color":"#000000"}},"rows":["a"]}}"##;

    let def = build(text);

    assert_eq!(
        def.sprite().get(Position::new(0, 0)),
        Some(&SpriteCell {
            glyph: Some('@'),
            fg_color: Some(color("#ffffff")),
            bg_color: Some(color("#000000")),
        })
    );
}

#[test]
fn a_glyph_with_an_accent_is_kept_whole() {
    let text = r##"{"render":{"layer":0,"palette":{"a":{"glyph":"é","fg_color":"#ffffff"}},"rows":["a"]}}"##;

    let def = build(text);

    assert_eq!(
        def.sprite().get(Position::new(0, 0)).unwrap().glyph,
        Some('é')
    );
}

#[test]
fn the_layer_is_kept() {
    let text = r##"{"render":{"layer":2,"palette":{"a":"#ffffff"},"rows":["a"]}}"##;

    let def = build(text);

    assert_eq!(def.layer(), 2);
}

//-----------------------------------------------------
// The collision
//-----------------------------------------------------

#[test]
fn a_missing_collision_means_nothing_is_solid() {
    let text = r##"{"render":{"layer":0,"palette":{"a":"#ffffff"},"rows":["aa","aa"]}}"##;

    let def = build(text);

    assert_eq!(def.collision().width(), 2);
    assert_eq!(def.collision().height(), 2);
    assert_eq!(def.collision().get(Position::new(0, 0)), Some(&false));
    assert_eq!(def.collision().get(Position::new(0, 1)), Some(&false));
    assert_eq!(def.collision().get(Position::new(1, 0)), Some(&false));
    assert_eq!(def.collision().get(Position::new(1, 1)), Some(&false));
}

#[test]
fn the_collision_has_the_size_of_the_sprite() {
    let def = build(PLAYER);

    assert_eq!(def.collision().width(), def.sprite().width());
    assert_eq!(def.collision().height(), def.sprite().height());
}

//-----------------------------------------------------
// The id
//-----------------------------------------------------

#[test]
fn the_id_is_stored_exactly_as_given() {
    let mut errors = Vec::new();

    let def = build_entity(
        GOBLIN,
        String::from("base:enemies/goblin"),
        Path::new("goblin.json"),
        &mut errors,
    )
    .unwrap();

    assert_eq!(def.name(), "base:enemies/goblin");
}

//-----------------------------------------------------
// Error accumulation
//-----------------------------------------------------

#[test]
fn valid_entity_builds_with_preexisting_errors() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["aa"]
        }
    }"##;

    let mut errors = vec![FileError::new(
        Path::new("previous.json").to_path_buf(),
        format!("previous definition error"),
    )];

    let previous_errors = errors.clone();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_some());
    assert_eq!(errors, previous_errors);
}

#[test]
fn invalid_entity_preserves_and_appends_errors() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#ffffff"
            },
            "rows": ["ab"]
        }
    }"##;

    let previous_error = FileError::new(
        Path::new("previous.json").to_path_buf(),
        format!("previous definition error"),
    );

    let mut errors = vec![previous_error.clone()];

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    );

    assert!(def.is_none());
    assert_eq!(errors.len(), 2);
    assert_eq!(errors[0], previous_error);

    assert_eq!(
        errors[1].message,
        "row 1, column 2: `b` is not in the palette"
    );

    assert_eq!(errors[1].path, Path::new("test.json"));
}

//-----------------------------------------------------
// Solid palette semantics
//-----------------------------------------------------

#[test]
fn solid_palette_entry_produces_an_opaque_cell() {
    let text = r##"{
        "render": {
            "layer": 1,
            "palette": {
                "a": "#3278c8"
            },
            "rows": ["a."]
        }
    }"##;

    let mut errors = Vec::new();

    let def = build_entity(
        text,
        String::from("base:test"),
        Path::new("test.json"),
        &mut errors,
    )
    .unwrap();

    assert!(errors.is_empty());

    let solid = def.sprite().get(Position::new(0, 0)).unwrap();

    let transparent = def.sprite().get(Position::new(0, 1)).unwrap();

    // Solid cell explicitly erases the underlying glyph.
    assert_eq!(solid.glyph, Some(' '));
    assert_eq!(solid.fg_color, None);
    assert_eq!(solid.bg_color, Some(Color::new(50, 120, 200)));

    // Transparent cell inherits every visual channel.
    assert_eq!(transparent.glyph, None);
    assert_eq!(transparent.fg_color, None);
    assert_eq!(transparent.bg_color, None);
}
