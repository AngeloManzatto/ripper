//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::grid::Grid;
use super::super::position::Position;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn a_new_grid_has_its_size_and_is_filled() {
    let grid = Grid::new(4, 3, 7);

    assert_eq!(grid.width(), 4);
    assert_eq!(grid.height(), 3);
    for row in 0..3 {
        for col in 0..4 {
            let position = Position::new(row, col);
            assert_eq!(grid.get(position), Some(&7));
        }
    }
}

#[test]
fn a_grid_can_hold_anything_that_can_be_cloned() {
    let letters = Grid::new(2, 2, 'x');
    let names = Grid::new(1, 1, String::from("wall"));

    assert_eq!(letters.get(Position::new(1, 1)), Some(&'x'));
    assert_eq!(names.get(Position::new(0, 0)), Some(&String::from("wall")));
}

#[test]
fn positions_are_row_then_column() {
    let grid = Grid::new(4, 3, 0);

    assert!(grid.in_bounds(Position::new(2, 3)));
    assert!(!grid.in_bounds(Position::new(3, 0)));
    assert!(!grid.in_bounds(Position::new(0, 4)));
}

#[test]
fn outside_the_grid_there_is_nothing() {
    let grid = Grid::new(4, 3, 0);

    assert_eq!(grid.get(Position::new(3, 0)), None);
    assert_eq!(grid.get(Position::new(0, 4)), None);
}

#[test]
fn a_column_past_the_edge_does_not_wrap_to_the_next_row() {
    let grid = Grid::new(4, 3, 0);

    assert_eq!(grid.get(Position::new(0, 4)), None);
}

#[test]
fn an_empty_grid_has_no_cells() {
    let grid = Grid::new(0, 0, 0);

    assert_eq!(grid.get(Position::new(0, 0)), None);
}

#[test]
fn grids_with_the_same_size_and_cells_are_equal() {
    assert_eq!(Grid::new(2, 2, 1), Grid::new(2, 2, 1));
    assert_ne!(Grid::new(2, 2, 1), Grid::new(2, 2, 2));
    assert_ne!(Grid::new(2, 1, 1), Grid::new(1, 2, 1));
}

#[test]
fn a_cell_can_be_changed_through_get_mut() {
    let mut grid = Grid::new(4, 3, 0);

    *grid.get_mut(Position::new(1, 2)).unwrap() = 9;

    assert_eq!(grid.get(Position::new(1, 2)), Some(&9));
}

#[test]
fn changing_one_cell_leaves_the_others_alone() {
    let mut grid = Grid::new(4, 3, 0);

    *grid.get_mut(Position::new(1, 2)).unwrap() = 9;

    let mut changed = 0;
    for row in 0..3 {
        for col in 0..4 {
            if grid.get(Position::new(row, col)) != Some(&0) {
                changed += 1;
            }
        }
    }
    assert_eq!(changed, 1);
}

#[test]
fn outside_the_grid_there_is_no_cell_to_change() {
    let mut grid = Grid::new(4, 3, 0);

    assert_eq!(grid.get_mut(Position::new(3, 0)), None);
    assert_eq!(grid.get_mut(Position::new(0, 4)), None);
    assert_eq!(grid, Grid::new(4, 3, 0));
}

#[test]
fn the_last_cell_of_the_last_row_can_be_changed() {
    let mut grid = Grid::new(4, 3, 0);

    *grid.get_mut(Position::new(2, 3)).unwrap() = 5;

    assert_eq!(grid.get(Position::new(2, 3)), Some(&5));
    assert_eq!(grid.get(Position::new(2, 2)), Some(&0));
}

//-----------------------------------------------------
// Grid iteration tests
//-----------------------------------------------------

#[test]
fn len_returns_number_of_cells() {
    let grid = Grid::new(4, 3, 0);

    assert_eq!(grid.len(), 12);
}

#[test]
fn nonempty_grid_is_not_empty() {
    let grid = Grid::new(4, 3, 0);

    assert!(!grid.is_empty());
}

#[test]
fn zero_width_grid_is_empty() {
    let grid = Grid::new(0, 3, 0);

    assert_eq!(grid.len(), 0);
    assert!(grid.is_empty());
}

#[test]
fn zero_height_grid_is_empty() {
    let grid = Grid::new(4, 0, 0);

    assert_eq!(grid.len(), 0);
    assert!(grid.is_empty());
}

#[test]
fn iter_follows_row_major_order() {
    let mut grid = Grid::new(3, 2, 0);

    *grid.get_mut(Position::new(0, 0)).unwrap() = 1;
    *grid.get_mut(Position::new(0, 1)).unwrap() = 2;
    *grid.get_mut(Position::new(0, 2)).unwrap() = 3;
    *grid.get_mut(Position::new(1, 0)).unwrap() = 4;
    *grid.get_mut(Position::new(1, 1)).unwrap() = 5;
    *grid.get_mut(Position::new(1, 2)).unwrap() = 6;

    let values: Vec<_> = grid.iter().copied().collect();

    assert_eq!(values, vec![1, 2, 3, 4, 5, 6]);
}

#[test]
fn iter_mut_updates_all_cells() {
    let mut grid = Grid::new(3, 2, 0);

    for (index, cell) in grid.iter_mut().enumerate() {
        *cell = index;
    }

    let values: Vec<_> = grid.iter().copied().collect();

    assert_eq!(values, vec![0, 1, 2, 3, 4, 5]);
}

#[test]
fn positions_follows_row_major_order() {
    let grid = Grid::new(3, 2, 0);

    let positions: Vec<_> = grid.positions().collect();

    assert_eq!(
        positions,
        vec![
            Position::new(0, 0),
            Position::new(0, 1),
            Position::new(0, 2),
            Position::new(1, 0),
            Position::new(1, 1),
            Position::new(1, 2),
        ]
    );
}

#[test]
fn empty_grid_has_no_positions() {
    let grid = Grid::new(0, 3, 0);

    assert_eq!(grid.positions().count(), 0);
}

#[test]
fn empty_grid_has_no_values() {
    let mut grid = Grid::new(3, 0, 0);

    assert_eq!(grid.iter().count(), 0);
    assert_eq!(grid.iter_mut().count(), 0);
}

#[test]
fn positions_and_values_are_aligned() {
    let mut grid = Grid::new(3, 2, 0);

    for (index, cell) in grid.iter_mut().enumerate() {
        *cell = index;
    }

    for (pos, cell) in grid.positions().zip(grid.iter()) {
        assert_eq!(grid.get(pos), Some(cell));
    }
}

//-----------------------------------------------------
// Grid dimension safety tests
//-----------------------------------------------------

#[test]
fn grid_supports_reference_world_dimensions() {
    let grid = Grid::new(128, 128, 0u8);

    assert_eq!(grid.width(), 128);
    assert_eq!(grid.height(), 128);
    assert_eq!(grid.len(), 16_384);
}

#[test]
#[should_panic(expected = "grid dimensions overflow")]
fn grid_rejects_width_overflow() {
    let _ = Grid::new(usize::MAX, 2, 0u8);
}

#[test]
#[should_panic(expected = "grid dimensions overflow")]
fn grid_rejects_height_overflow() {
    let _ = Grid::new(2, usize::MAX, 0u8);
}

#[test]
fn zero_width_with_large_height_is_valid() {
    let grid = Grid::new(0, usize::MAX, 0u8);

    assert_eq!(grid.len(), 0);
    assert!(grid.is_empty());
}

#[test]
fn zero_height_with_large_width_is_valid() {
    let grid = Grid::new(usize::MAX, 0, 0u8);

    assert_eq!(grid.len(), 0);
    assert!(grid.is_empty());
}
