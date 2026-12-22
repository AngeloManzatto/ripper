//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::store::Store;
use crate::ripper::world::level::Level;

//-----------------------------------------------------
// LevelStore
//-----------------------------------------------------

/// Stores independently identified runtime levels.
pub type LevelStore = Store<Level>;
