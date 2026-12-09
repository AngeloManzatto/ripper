//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashSet;

use crate::ripper::core::position::{Offset, Position};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn new_preserves_coordinates() {
    let pos = Position::new(2, 5);

    assert_eq!(pos.row, 2);
    assert_eq!(pos.col, 5);
}

#[test]
fn origin_is_valid() {
    let pos = Position::new(0, 0);

    assert_eq!(pos.row, 0);
    assert_eq!(pos.col, 0);
}

#[test]
fn position_uses_value_equality() {
    assert_eq!(
        Position::new(2, 5),
        Position::new(2, 5)
    );
}

#[test]
fn row_and_column_are_distinct() {
    assert_ne!(
        Position::new(2, 5),
        Position::new(5, 2)
    );
}

#[test]
fn position_is_copy() {
    let original = Position::new(2, 5);
    let copied = original;

    assert_eq!(original, copied);
}

#[test]
fn position_can_be_used_in_hash_set() {
    let mut visited = HashSet::new();

    assert!(visited.insert(Position::new(2, 5)));
    assert!(!visited.insert(Position::new(2, 5)));
    assert!(visited.insert(Position::new(5, 2)));

    assert_eq!(visited.len(), 2);
}

#[test]
fn position_can_be_a_constant() {
    const ORIGIN: Position = Position::new(0, 0);

    assert_eq!(ORIGIN.row, 0);
    assert_eq!(ORIGIN.col, 0);
}

//-----------------------------------------------------
// Offset tests
//-----------------------------------------------------

#[test]
fn offset_preserves_displacement() {
    let offset = Offset::new(-2, 3);

    assert_eq!(offset.row, -2);
    assert_eq!(offset.col, 3);
}

#[test]
fn positive_offset() {
    let pos = Position::new(2, 3);

    assert_eq!(
        pos.offset(Offset::new(1, 2)),
        Some(Position::new(3, 5))
    );
}

#[test]
fn negative_offset() {
    let pos = Position::new(3, 5);

    assert_eq!(
        pos.offset(Offset::new(-1, -2)),
        Some(Position::new(2, 3))
    );
}

#[test]
fn mixed_offset() {
    let pos = Position::new(3, 5);

    assert_eq!(
        pos.offset(Offset::new(-1, 2)),
        Some(Position::new(2, 7))
    );
}

#[test]
fn zero_offset_preserves_position() {
    let pos = Position::new(2, 5);

    assert_eq!(
        pos.offset(Offset::new(0, 0)),
        Some(pos)
    );
}

#[test]
fn offset_can_reach_origin() {
    let pos = Position::new(2, 5);

    assert_eq!(
        pos.offset(Offset::new(-2, -5)),
        Some(Position::new(0, 0))
    );
}

#[test]
fn offset_rejects_row_underflow() {
    let pos = Position::new(0, 5);

    assert_eq!(pos.offset(Offset::new(-1, 0)), None);
}

#[test]
fn offset_rejects_column_underflow() {
    let pos = Position::new(5, 0);

    assert_eq!(pos.offset(Offset::new(0, -1)), None);
}

#[test]
fn offset_rejects_row_overflow() {
    let pos = Position::new(usize::MAX, 0);

    assert_eq!(pos.offset(Offset::new(1, 0)), None);
}

#[test]
fn offset_rejects_column_overflow() {
    let pos = Position::new(0, usize::MAX);

    assert_eq!(pos.offset(Offset::new(0, 1)), None);
}