//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;

use crate::ripper::world::spatial::footprint::{
    FootprintBoundsError, FootprintError, solid_cells, validate_footprint_bounds,
};

//-----------------------------------------------------
// Tests - Solid Cells
//-----------------------------------------------------

#[test]
fn single_solid_cell_matches_anchor() {
    let collision = Grid::new(1, 1, true);
    let anchor = Position::new(4, 7);

    let cells = solid_cells(anchor, &collision).unwrap();

    assert_eq!(cells, vec![anchor]);
}

#[test]
fn translates_only_solid_cells() {
    let mut collision = Grid::new(2, 2, false);

    *collision.get_mut(Position::new(0, 0)).unwrap() = true;
    *collision.get_mut(Position::new(1, 0)).unwrap() = true;
    *collision.get_mut(Position::new(1, 1)).unwrap() = true;

    let cells = solid_cells(Position::new(4, 7), &collision).unwrap();

    assert_eq!(
        cells,
        vec![
            Position::new(4, 7),
            Position::new(5, 7),
            Position::new(5, 8),
        ]
    );
}

#[test]
fn preserves_row_major_order() {
    let collision = Grid::new(3, 2, true);

    let cells = solid_cells(Position::new(1, 2), &collision).unwrap();

    assert_eq!(
        cells,
        vec![
            Position::new(1, 2),
            Position::new(1, 3),
            Position::new(1, 4),
            Position::new(2, 2),
            Position::new(2, 3),
            Position::new(2, 4),
        ]
    );
}

#[test]
fn non_solid_mask_has_empty_footprint() {
    let collision = Grid::new(3, 3, false);

    let cells = solid_cells(Position::new(usize::MAX, usize::MAX), &collision).unwrap();

    assert!(cells.is_empty());
}

#[test]
fn empty_mask_has_empty_footprint() {
    let collision = Grid::new(0, 0, false);

    let cells = solid_cells(Position::new(0, 0), &collision).unwrap();

    assert!(cells.is_empty());
}

//-----------------------------------------------------
// Tests - Coordinate Overflow
//-----------------------------------------------------

#[test]
fn rejects_row_overflow() {
    let collision = Grid::new(1, 2, true);
    let anchor = Position::new(usize::MAX, 0);

    assert_eq!(
        solid_cells(anchor, &collision),
        Err(FootprintError::PositionOverflow {
            anchor,
            local: Position::new(1, 0),
        })
    );
}

#[test]
fn rejects_column_overflow() {
    let collision = Grid::new(2, 1, true);
    let anchor = Position::new(0, usize::MAX);

    assert_eq!(
        solid_cells(anchor, &collision),
        Err(FootprintError::PositionOverflow {
            anchor,
            local: Position::new(0, 1),
        })
    );
}

#[test]
fn maximum_representable_position_is_valid() {
    let collision = Grid::new(1, 1, true);
    let anchor = Position::new(usize::MAX, usize::MAX);

    let cells = solid_cells(anchor, &collision).unwrap();

    assert_eq!(cells, vec![anchor]);
}

//-----------------------------------------------------
// Tests - Footprint Bounds
//-----------------------------------------------------

#[test]
fn accepts_footprint_inside_grid() {
    let grid = Grid::new(5, 5, ());

    let cells = vec![
        Position::new(1, 1),
        Position::new(1, 2),
        Position::new(2, 1),
    ];

    assert_eq!(validate_footprint_bounds(&cells, &grid), Ok(()));
}

#[test]
fn accepts_footprint_at_grid_boundary() {
    let grid = Grid::new(4, 3, ());

    let cells = vec![Position::new(0, 0), Position::new(2, 3)];

    assert_eq!(validate_footprint_bounds(&cells, &grid), Ok(()));
}

#[test]
fn rejects_footprint_beyond_right_boundary() {
    let grid = Grid::new(4, 3, ());

    let cells = vec![Position::new(2, 3), Position::new(2, 4)];

    assert_eq!(
        validate_footprint_bounds(&cells, &grid),
        Err(FootprintBoundsError {
            position: Position::new(2, 4),
        })
    );
}

#[test]
fn rejects_footprint_beyond_bottom_boundary() {
    let grid = Grid::new(4, 3, ());

    let cells = vec![Position::new(2, 3), Position::new(3, 3)];

    assert_eq!(
        validate_footprint_bounds(&cells, &grid),
        Err(FootprintBoundsError {
            position: Position::new(3, 3),
        })
    );
}

#[test]
fn accepts_empty_footprint() {
    let grid = Grid::new(0, 0, ());

    assert_eq!(validate_footprint_bounds(&[], &grid), Ok(()));
}

#[test]
fn reports_first_out_of_bounds_position() {
    let grid = Grid::new(3, 3, ());

    let cells = vec![
        Position::new(1, 1),
        Position::new(usize::MAX, 0),
        Position::new(0, usize::MAX),
    ];

    assert_eq!(
        validate_footprint_bounds(&cells, &grid),
        Err(FootprintBoundsError {
            position: Position::new(usize::MAX, 0),
        })
    );
}

#[test]
fn ignores_non_solid_cells_beyond_boundary() {
    let grid = Grid::new(3, 3, ());
    let mut collision = Grid::new(2, 2, false);

    *collision.get_mut(Position::new(0, 0)).unwrap() = true;

    let cells = solid_cells(Position::new(2, 2), &collision).unwrap();

    assert_eq!(validate_footprint_bounds(&cells, &grid), Ok(()));
}
