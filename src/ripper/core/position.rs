//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

//-----------------------------------------------------
// Position
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    pub row: usize,
    pub col: usize,
}

//-----------------------------------------------------
// Position impl
//-----------------------------------------------------

impl Position {
    pub const fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }

    pub fn offset(self, offset: Offset) -> Option<Self> {
        Some(Self {
            row: self.row.checked_add_signed(offset.row)?,
            col: self.col.checked_add_signed(offset.col)?,
        })
    }
}

//-----------------------------------------------------
// Offset
//-----------------------------------------------------

/// A relative displacement in row-column order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Offset {
    pub row: isize,
    pub col: isize,
}

//-----------------------------------------------------
// Offset impl
//-----------------------------------------------------

impl Offset {
    pub const fn new(row: isize, col: isize) -> Self {
        Self { row, col }
    }
}
