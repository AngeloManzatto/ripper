//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::sprite::SpriteCell;
use crate::ripper::core::color::Color;
use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;

use crate::ripper::render::frame::{
    blank_frame,
    Cell,
};

use crate::ripper::render::paint::paint_sprite;

//-----------------------------------------------------
// Test Helpers
//-----------------------------------------------------

fn glyph(ch: char) -> SpriteCell {
    SpriteCell {
        glyph: Some(ch),
        ..Default::default()
    }
}

//-----------------------------------------------------
// Sprite Painting
//-----------------------------------------------------

#[test]
fn sprite_is_painted_at_requested_anchor() {
    let mut frame = blank_frame(5, 4);

    let mut sprite = Grid::new(
        2,
        1,
        glyph('A'),
    );

    *sprite.get_mut(Position::new(0, 1))
        .unwrap() = glyph('B');

    paint_sprite(
        &mut frame,
        &sprite,
        Position::new(2, 1),
    );

    assert_eq!(
        frame.get(Position::new(2, 1)).unwrap().glyph,
        'A'
    );

    assert_eq!(
        frame.get(Position::new(2, 2)).unwrap().glyph,
        'B'
    );

    assert_eq!(
        frame.get(Position::new(0, 0)),
        Some(&Cell::blank())
    );
}

#[test]
fn sprite_painting_preserves_transparency() {
    let below = Cell::new(
        '.',
        Color::new(100, 100, 100),
        Color::new(20, 20, 20),
    );

    let mut frame = Grid::new(2, 1, below);

    let mut sprite = Grid::new(
        2,
        1,
        SpriteCell::default(),
    );

    let background = Color::new(255, 0, 0);

    *sprite.get_mut(Position::new(0, 1))
        .unwrap() = SpriteCell {
            glyph: Some(' '),
            fg_color: None,
            bg_color: Some(background),
        };

    paint_sprite(
        &mut frame,
        &sprite,
        Position::new(0, 0),
    );

    assert_eq!(
        frame.get(Position::new(0, 0)),
        Some(&below)
    );

    assert_eq!(
        frame.get(Position::new(0, 1)),
        Some(&Cell::new(
            ' ',
            below.fg_color,
            background,
        ))
    );
}

#[test]
fn sprite_is_clipped_at_frame_boundaries() {
    let mut frame = blank_frame(4, 3);

    let sprite = Grid::new(
        3,
        3,
        glyph('X'),
    );

    paint_sprite(
        &mut frame,
        &sprite,
        Position::new(1, 2),
    );

    for row in 0..3 {
        for col in 0..4 {
            let expected = if row >= 1 && col >= 2 {
                'X'
            } else {
                ' '
            };

            assert_eq!(
                frame.get(Position::new(row, col))
                    .unwrap()
                    .glyph,
                expected
            );
        }
    }
}

#[test]
fn sprite_painting_ignores_out_of_bounds_anchors() {
    let mut frame = blank_frame(3, 2);

    let sprite = Grid::new(
        2,
        2,
        glyph('X'),
    );

    let anchors = [
        Position::new(2, 0),
        Position::new(0, 3),
        Position::new(usize::MAX, usize::MAX),
    ];

    for anchor in anchors {
        paint_sprite(
            &mut frame,
            &sprite,
            anchor,
        );

        assert_eq!(
            frame,
            blank_frame(3, 2)
        );
    }
}

#[test]
fn sprite_painting_handles_empty_grids() {
    let mut frame = blank_frame(3, 2);

    let empty_sprite = Grid::new(
        0,
        0,
        SpriteCell::default(),
    );

    paint_sprite(
        &mut frame,
        &empty_sprite,
        Position::new(0, 0),
    );

    assert_eq!(frame, blank_frame(3, 2));

    let mut empty_frame = blank_frame(0, 0);

    let sprite = Grid::new(
        2,
        2,
        glyph('X'),
    );

    paint_sprite(
        &mut empty_frame,
        &sprite,
        Position::new(0, 0),
    );

    assert!(empty_frame.is_empty());
}