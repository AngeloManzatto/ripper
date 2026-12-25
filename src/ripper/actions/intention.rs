//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::position::Offset;
use crate::ripper::content::ids::ActionDefId;

//-----------------------------------------------------
// ActionIntent
//-----------------------------------------------------

/// Represents a strongly typed action intention.
///
/// Describes what an entity attempts to do without
/// specifying how the intention was generated.
///
/// An intention does not contain an actor identity,
/// guarantee execution or modify the world.
///
/// Its interpretation and resolution are responsibilities
/// of the simulation layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActionIntent {
    /// Requests no active operation.
    Wait,

    /// Requests a relative displacement from the
    /// entity's current anchor position.
    ///
    /// Does not imply that the displacement is permitted
    /// or that intermediate positions are traversable.
    Move { offset: Offset },

    Invoke {
        def_id: ActionDefId,
    },
}
