//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::position::Position;

//-----------------------------------------------------
// Grid
//-----------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    cells: Vec<T>,
}

//-----------------------------------------------------
// Grid constructor
//-----------------------------------------------------

impl<T: Clone> Grid<T> {
    pub fn new(width: usize, height: usize, fill: T) -> Self {
        let len = width
            .checked_mul(height)
            .expect("grid dimensions overflow");

        Self {
            width,
            height,
            cells: vec![fill; len],
        }
    }
}

//-----------------------------------------------------
// Grid methods
//-----------------------------------------------------

impl<T> Grid<T> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn in_bounds(&self, pos: Position) -> bool {
        pos.row < self.height && pos.col < self.width
    }

    pub fn get(&self, pos: Position) -> Option<&T> {

        if !self.in_bounds(pos) {
            return None;
        }

        self.cells.get(pos.row * self.width + pos.col)
    }

    pub fn get_mut(&mut self, pos: Position) -> Option<&mut T> {
        if !self.in_bounds(pos) {
            return None;
        }

        self.cells.get_mut(pos.row * self.width + pos.col)
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.cells.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.cells.iter_mut()
    }

    pub fn positions(&self) -> impl Iterator<Item = Position> {
        let width = self.width;
        let height = self.height;

        (0..height).flat_map(move |row| {
            (0..width).map(move |col| Position::new(row, col))
        })
    }
}
