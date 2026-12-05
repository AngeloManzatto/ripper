//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::sprite::SpriteCell;
use crate::ripper::content::table::Named;
use crate::ripper::core::color::Color;

use super::super::kinds::entity::build::build_entity;
use super::fixture::{GOBLIN, PLAYER};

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
        glyph: None,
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
        def.sprite().get((0, 0)),
        Some(&SpriteCell {
            glyph: Some('g'),
            fg_color: Some(color("#6edc6e")),
            bg_color: None
        })
    );
    assert_eq!(def.collision().get((0, 0)), Some(&true));
}

#[test]
fn the_player_is_built() {
    let def = build(PLAYER);

    assert_eq!(def.sprite().width(), 2);
    assert_eq!(def.sprite().height(), 2);

    assert_eq!(def.sprite().get((0, 0)), Some(&block("#f0c8a0")));
    assert_eq!(def.sprite().get((0, 1)), Some(&block("#f0c8a0")));
    assert_eq!(def.sprite().get((1, 0)), Some(&block("#3a6fd8")));
    assert_eq!(def.sprite().get((1, 1)), Some(&block("#2a4a99")));

    assert_eq!(def.collision().get((0, 0)), Some(&false));
    assert_eq!(def.collision().get((0, 1)), Some(&false));
    assert_eq!(def.collision().get((1, 0)), Some(&true));
    assert_eq!(def.collision().get((1, 1)), Some(&true));
}

//-----------------------------------------------------
// The sprite
//-----------------------------------------------------

#[test]
fn the_first_index_is_the_row_and_the_second_the_column() {
    let text = r##"{"render":{"layer":0,"palette":{"a":"#010101","b":"#020202","c":"#030303","d":"#040404"},"rows":["ab","cd"]}}"##;

    let def = build(text);

    assert_eq!(def.sprite().get((0, 1)), Some(&block("#020202")));
    assert_eq!(def.sprite().get((1, 0)), Some(&block("#030303")));
}

#[test]
fn a_dot_is_an_empty_cell() {
    let text = r##"{"render":{"layer":0,"palette":{"a":"#ffffff"},"rows":[".a"]}}"##;

    let def = build(text);

    assert_eq!(def.sprite().get((0, 0)), Some(&SpriteCell::default()));
    assert_eq!(def.sprite().get((0, 1)), Some(&block("#ffffff")));
}

#[test]
fn a_cell_keeps_its_glyph_and_both_colours() {
    let text = r##"{"render":{"layer":0,"palette":{"a":{"glyph":"@","fg_color":"#ffffff","bg_color":"#000000"}},"rows":["a"]}}"##;

    let def = build(text);

    assert_eq!(
        def.sprite().get((0, 0)),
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

    assert_eq!(def.sprite().get((0, 0)).unwrap().glyph, Some('é'));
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
    assert_eq!(def.collision().get((0, 0)), Some(&false));
    assert_eq!(def.collision().get((0, 1)), Some(&false));
    assert_eq!(def.collision().get((1, 0)), Some(&false));
    assert_eq!(def.collision().get((1, 1)), Some(&false));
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
