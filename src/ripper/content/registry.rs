//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::defs::entity::EntityDef;
use super::defs::event::EventDef;
use super::defs::sound::SoundDef;
use super::defs::terrain::TerrainDef;
use super::defs::action::ActionDef;

use super::ids::{Id, MAX_DEFS_PER_KIND};
use super::table::{Named, Table};

//-----------------------------------------------------
// Registered
//-----------------------------------------------------

/// A kind of definition that a registry keeps a table of.
///
/// Implementing this for a def type is what makes the registry's generic
/// methods (`table`, `get`, `id_of`) work for it.
pub trait Registered: Named + Sized {
    /// What the kind is called in messages.
    const NAME: &'static str;

    /// The table of this kind inside a registry.
    fn table_in(registry: &Registry) -> &Table<Self>;
}

//-----------------------------------------------------
// TerrainDef Registered
//-----------------------------------------------------

impl Registered for TerrainDef {
    const NAME: &'static str = "terrain";

    fn table_in(registry: &Registry) -> &Table<TerrainDef> {
        &registry.terrains
    }
}

//-----------------------------------------------------
// EntityDef Registered
//-----------------------------------------------------

impl Registered for EntityDef {
    const NAME: &'static str = "entity";

    fn table_in(registry: &Registry) -> &Table<EntityDef> {
        &registry.entities
    }
}

//-----------------------------------------------------
// SoundDef Registered
//-----------------------------------------------------

impl Registered for SoundDef {
    const NAME: &'static str = "sound";

    fn table_in(registry: &Registry) -> &Table<SoundDef> {
        &registry.sounds
    }
}

//-----------------------------------------------------
// ActionDef Registered
//-----------------------------------------------------

impl Registered for ActionDef {
    const NAME: &'static str = "action";

    fn table_in(registry: &Registry) -> &Table<Self> {
        &registry.actions
    }
}

//-----------------------------------------------------
// EventDef Registered
//-----------------------------------------------------

impl Registered for EventDef {
    const NAME: &'static str = "event";

    fn table_in(registry: &Registry) -> &Table<Self> {
        &registry.events
    }
}

//-----------------------------------------------------
// Registry Defs
//-----------------------------------------------------

/// Everything the loader hands to `Registry::new`, one list per kind.
/// A kind left out stays empty, thanks to `Default`.
#[derive(Debug, Default)]
pub struct RegistryDefs {
    pub terrains: Vec<TerrainDef>,
    pub entities: Vec<EntityDef>,
    pub sounds: Vec<SoundDef>,
    pub events: Vec<EventDef>,
    pub actions: Vec<ActionDef>,
}

//-----------------------------------------------------
// Registry
//-----------------------------------------------------

/// All the definitions the game knows about, one table per kind.
///
/// Built once and never changed. It only holds definitions and answers
/// lookups by id or by name, the same way for every kind.
#[derive(Debug)]
pub struct Registry {
    terrains: Table<TerrainDef>,
    entities: Table<EntityDef>,
    sounds: Table<SoundDef>,
    events: Table<EventDef>,
    actions: Table<ActionDef>,
}

impl Registry {
    /// Builds the registry from one list of definitions per kind.
    ///
    /// Panics if a kind has more definitions than an id can reach, or if two
    /// definitions of a kind share a name. The loader reports both as errors
    /// before it gets here.
    pub fn new(defs: RegistryDefs) -> Registry {
        Registry {
            terrains: build_table(defs.terrains),
            entities: build_table(defs.entities),
            sounds: build_table(defs.sounds),
            events: build_table(defs.events),
            actions: build_table(defs.actions),
        }
    }

    /// The table of one kind.
    pub fn table<D: Registered>(&self) -> &Table<D> {
        D::table_in(self)
    }

    /// Returns the definition with this id.
    /// Panics if the id is out of range.
    pub fn get<D: Registered>(&self, id: Id<D>) -> &D {
        self.try_get(id)
            .unwrap_or_else(|| panic!("{} id out of range", D::NAME))
    }

    /// The id of the definition with this name, if there is one.
    pub fn id_of<D: Registered>(&self, name: &str) -> Option<Id<D>> {
        D::table_in(self).position_of(name).map(Id::from_position)
    }

    /// Returns the definition with this id, if it exists.
    pub fn try_get<D: Registered>(&self, id: Id<D>) -> Option<&D> {
        self.table::<D>().get(id.position())
    }
}

//-----------------------------------------------------
// Build table
//-----------------------------------------------------

/// Builds the table of one kind, refusing more definitions than an id can reach.
fn build_table<D: Registered>(defs: Vec<D>) -> Table<D> {
    assert!(
        defs.len() <= MAX_DEFS_PER_KIND,
        "too many {} definitions: {} (at most {})",
        D::NAME,
        defs.len(),
        MAX_DEFS_PER_KIND
    );
    Table::new(defs)
}
