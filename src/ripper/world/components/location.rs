//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::position::Position;
use crate::ripper::world::ids::LevelId;

//-----------------------------------------------------
// Location
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Location {
    level_id: LevelId,
    position: Position,
}

//-----------------------------------------------------
// Location impl
//-----------------------------------------------------

impl Location {
    pub const fn new(
        level_id: LevelId,
        position: Position,
    ) -> Self {
        Self {
            level_id,
            position,
        }
    }

    pub const fn level_id(&self) -> LevelId {
        self.level_id
    }

    pub const fn position(&self) -> Position {
        self.position
    }
}