//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

use super::defs::entity::EntityDef;
use super::defs::event::EventDef;
use super::defs::sound::SoundDef;
use super::defs::terrain::TerrainDef;
use super::defs::action::ActionDef;

//-----------------------------------------------------
// Constants
//-----------------------------------------------------

/// The most definitions one table can hold: an id is a `u16` position.
pub const MAX_DEFS_PER_KIND: usize = u16::MAX as usize + 1;

//-----------------------------------------------------
// Id
//-----------------------------------------------------

/// A position in the table of kind `D`.
///
/// `D` only labels the kind. An `Id<TerrainDef>` cannot be used where an
/// `Id<EntityDef>` is expected, though both are a single `u16` underneath.
/// Positions depend on load order, so ids are for use at run time. Anything
/// that is saved should store names instead.
pub struct Id<D> {
    index: u16,
    kind: PhantomData<D>,
}

//-----------------------------------------------------
// Clone, Copy, PartialEq, Eq, Hash, Debug
//-----------------------------------------------------

impl<D> Clone for Id<D> {
    fn clone(&self) -> Id<D> {
        *self
    }
}

impl<D> Copy for Id<D> {}

impl<D> PartialEq for Id<D> {
    fn eq(&self, other: &Id<D>) -> bool {
        self.index == other.index
    }
}

impl<D> Eq for Id<D> {}

impl<D> Hash for Id<D> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.index.hash(state);
    }
}

impl<D> fmt::Debug for Id<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Id({})", self.index)
    }
}

//-----------------------------------------------------
// PartialOrd, Ord
//-----------------------------------------------------

impl<D> PartialOrd for Id<D> {
    fn partial_cmp(&self, other: &Id<D>) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<D> Ord for Id<D> {
    fn cmp(&self, other: &Id<D>) -> Ordering {
        self.index.cmp(&other.index)
    }
}

//-----------------------------------------------------
// Id implementation
//-----------------------------------------------------

impl<D> Id<D> {
    /// Builds an id from a number that is known to fit. Usable in constants.
    pub const fn new(index: u16) -> Id<D> {
        Id {
            index,
            kind: PhantomData,
        }
    }

    /// The id of the definition at this position in its table.
    /// Panics if the position does not fit in a u16, instead of wrapping around.
    pub fn from_position(position: usize) -> Id<D> {
        let index = u16::try_from(position).expect("a table holds at most 65536 definitions");
        Id {
            index,
            kind: PhantomData,
        }
    }

    /// The position of this definition in its table.
    pub fn position(self) -> usize {
        self.index as usize
    }
}

//-----------------------------------------------------
// Ids per kind
//-----------------------------------------------------

/// The id of a terrain definition.
pub type TerrainDefId = Id<TerrainDef>;

/// The id of an entity definition.
pub type EntityDefId = Id<EntityDef>;

/// The id of a sound definition.
pub type SoundDefId = Id<SoundDef>;

/// Identifies an event definition in the content registry.
pub type EventDefId = Id<EventDef>;

///The id of an action definition
pub type ActionDefId = Id<ActionDef>;