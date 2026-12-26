//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use ripper::ripper::core::grid::Grid;
use ripper::ripper::core::position::Position;

#[derive(Clone, Debug, PartialEq)]
enum CellType {
    Empty,
    Wall
}

//-----------------------------------------------------
// Main
//-----------------------------------------------------

fn main() {

    // Build new grid
    let mut grid = Grid::new(10, 8, CellType::Empty);

    // Change one cell
    let grid_cell = grid.get_mut(Position { row:2, col: 3 }).unwrap();
    *grid_cell = CellType::Wall;

    println!("Grid has width of {} and height of {}", grid.width(), grid.height());

    // Create a diagonal wall. We cannot use directly grid.positions() here since it is an immutable borrow
    let positions: Vec<Position> = grid.positions().collect();

    for position in positions{
        
        if position.col == position.row {
            let cell = grid.get_mut(position).unwrap();
            *cell = CellType::Wall;
        }

    }



   
}