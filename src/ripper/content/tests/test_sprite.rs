//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::sprite::SpriteCell;

use crate::ripper::core::color::Color;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn a_default_cell_sets_nothing() {
    let cell = SpriteCell::default();

    assert_eq!(cell.glyph, None);
    assert_eq!(cell.fg_color, None);
    assert_eq!(cell.bg_color, None);
}

#[test]
fn a_cell_keeps_what_it_is_given() {
    let cell = SpriteCell {
        glyph: Some('g'),
        fg_color: Some(Color::new(1, 2, 3)),
        bg_color: None,
    };

    assert_eq!(cell.glyph, Some('g'));
    assert_eq!(cell.fg_color, Some(Color::new(1, 2, 3)));
    assert_eq!(cell.bg_color, None);
}

#[test]
fn cells_are_equal_when_every_channel_is_equal() {
    let a = SpriteCell { glyph: Some('x'), ..SpriteCell::default() };
    let b = SpriteCell { glyph: Some('x'), ..SpriteCell::default() };
    let c = SpriteCell { glyph: Some('y'), ..SpriteCell::default() };

    assert_eq!(a, b);
    assert_ne!(a, c);
}