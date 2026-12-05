//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::sprite::SpriteCell;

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
fn cells_are_equal_when_every_channel_is_equal() {
    let a = SpriteCell {
        glyph: Some('x'),
        ..SpriteCell::default()
    };
    let b = SpriteCell {
        glyph: Some('x'),
        ..SpriteCell::default()
    };
    let c = SpriteCell {
        glyph: Some('y'),
        ..SpriteCell::default()
    };

    assert_eq!(a, b);
    assert_ne!(a, c);
}
