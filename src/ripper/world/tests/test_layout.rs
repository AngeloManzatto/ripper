//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::layout::{LayoutError, parse_layout};

use crate::ripper::content::ids::TerrainDefId;
use crate::ripper::content::{Registry, RegistryDefs};
use crate::ripper::core::position::Position;

use crate::ripper::test_support::{EMPTY_ID, WALL_ID, base_registry, block, empty, void, wall};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn a_layout_becomes_a_grid_of_terrain_ids() {
    let grid = parse_layout("#.\n.#", &base_registry()).unwrap();

    assert_eq!(grid.get(Position::new(0, 0)), Some(&WALL_ID));
    assert_eq!(grid.get(Position::new(0, 1)), Some(&EMPTY_ID));
    assert_eq!(grid.get(Position::new(1, 0)), Some(&EMPTY_ID));
    assert_eq!(grid.get(Position::new(1, 1)), Some(&WALL_ID));
}

#[test]
fn the_grid_has_the_size_of_the_text() {
    let grid = parse_layout("###\n...", &base_registry()).unwrap();

    assert_eq!(grid.width(), 3);
    assert_eq!(grid.height(), 2);
}

#[test]
fn rows_come_before_columns() {
    let grid = parse_layout("#..\n...", &base_registry()).unwrap();

    assert_eq!(grid.get(Position::new(0, 0)), Some(&WALL_ID));
    assert_eq!(grid.get(Position::new(1, 2)), Some(&EMPTY_ID));
    assert_eq!(grid.get(Position::new(2, 0)), None);
}

#[test]
fn a_final_newline_adds_no_row() {
    let grid = parse_layout("##\n..\n", &base_registry()).unwrap();

    assert_eq!(grid.height(), 2);
}

#[test]
fn windows_line_endings_are_read_like_any_other() {
    let grid = parse_layout("##\r\n..\r\n", &base_registry()).unwrap();

    assert_eq!(grid.width(), 2);
    assert_eq!(grid.height(), 2);
}

#[test]
fn no_text_is_an_error() {
    assert_eq!(
        parse_layout("", &base_registry()).unwrap_err(),
        vec![LayoutError::Empty]
    );
}

#[test]
fn only_a_blank_line_is_an_error() {
    assert_eq!(
        parse_layout("\n", &base_registry()).unwrap_err(),
        vec![LayoutError::Empty]
    );
}

#[test]
fn a_row_of_another_length_is_reported_with_its_row_and_sizes() {
    let errors = parse_layout("###\n##", &base_registry()).unwrap_err();

    assert_eq!(
        errors,
        vec![LayoutError::RaggedRow {
            row: 1,
            expected: 3,
            found: 2
        }]
    );
}

#[test]
fn every_row_of_another_length_is_reported() {
    let errors = parse_layout("###\n##\n####", &base_registry()).unwrap_err();

    assert_eq!(errors.len(), 2);
}

#[test]
fn an_unknown_glyph_is_reported_with_its_position() {
    let errors = parse_layout("#.\n.?", &base_registry()).unwrap_err();

    assert_eq!(
        errors,
        vec![LayoutError::UnknownGlyph {
            row: 1,
            col: 1,
            glyph: '?'
        }]
    );
}

#[test]
fn every_unknown_glyph_is_reported_together() {
    let errors = parse_layout("?.\n!#", &base_registry()).unwrap_err();

    assert_eq!(errors.len(), 2);
}

#[test]
fn a_ragged_row_and_an_unknown_glyph_are_reported_together() {
    let errors = parse_layout("#?\n###", &base_registry()).unwrap_err();

    assert_eq!(errors.len(), 2);
}

#[test]
fn a_glyph_wider_than_one_byte_is_still_one_column() {
    let registry = Registry::new(RegistryDefs {
        terrains: vec![empty(), wall(), block()],
        ..Default::default()
    });

    let grid = parse_layout("▓▓\n▓.", &registry).unwrap();

    assert_eq!(grid.width(), 2);
    assert_eq!(grid.get(Position::new(0, 1)), Some(&TerrainDefId::new(2)));
}

#[test]
fn a_terrain_without_a_glyph_still_takes_its_position() {
    let registry = Registry::new(RegistryDefs {
        terrains: vec![void(), wall()],
        ..Default::default()
    });

    let grid = parse_layout("#", &registry).unwrap();

    assert_eq!(grid.get(Position::new(0, 0)), Some(&TerrainDefId::new(1)));
}
