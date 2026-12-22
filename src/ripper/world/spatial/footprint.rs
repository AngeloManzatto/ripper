//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;

//-----------------------------------------------------
// FootprintError
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FootprintError {
    PositionOverflow { anchor: Position, local: Position },
}

//-----------------------------------------------------
// FootprintBoundsError
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FootprintBoundsError {
    pub position: Position,
}

//-----------------------------------------------------
// Solid Cells
//-----------------------------------------------------

/// Translates the solid cells of a collision mask
/// into world coordinates relative to an anchor.
///
/// Positions are returned in row-major order.
///
/// Does not validate level boundaries, terrain
/// walkability or collisions with other entities.
pub fn solid_cells(
    anchor: Position,
    collision: &Grid<bool>,
) -> Result<Vec<Position>, FootprintError> {
    let mut cells = Vec::new();

    for (&solid, local) in collision.iter().zip(collision.positions()) {
        if !solid {
            continue;
        }

        let error = FootprintError::PositionOverflow { anchor, local };

        let row = anchor.row.checked_add(local.row).ok_or(error)?;

        let col = anchor.col.checked_add(local.col).ok_or(error)?;

        cells.push(Position::new(row, col));
    }

    Ok(cells)
}

//-----------------------------------------------------
// Validate Footprint Bounds
//-----------------------------------------------------

/// Validates that every solid footprint cell lies
/// within the boundaries of the supplied grid.
///
/// Returns the first out-of-bounds position.
///
/// Does not validate the entity anchor, terrain
/// walkability or collisions with other entities.
pub fn validate_footprint_bounds<T>(
    cells: &[Position],
    grid: &Grid<T>,
) -> Result<(), FootprintBoundsError> {
    for &position in cells {
        if !grid.in_bounds(position) {
            return Err(FootprintBoundsError { position });
        }
    }

    Ok(())
}
