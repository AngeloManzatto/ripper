//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashMap;

//-----------------------------------------------------
// Named trait
//-----------------------------------------------------

/// Anything that has a unique name inside its table.
pub trait Named {
    fn name(&self) -> &str;
}

//-----------------------------------------------------
// Table
//-----------------------------------------------------

/// All definitions of one kind, in order, found by position or by name.
#[derive(Debug)]
pub struct Table<D> {
    defs: Vec<D>,
    by_name: HashMap<String, usize>,
}

impl<D: Named> Table<D> {
    /// Builds a table. A definition's position is its place in `defs`.
    ///
    /// Panics if two definitions share a name.
    pub fn new(defs: Vec<D>) -> Table<D> {
        let mut by_name = HashMap::new();
        for (position, def) in defs.iter().enumerate() {
            let previous = by_name.insert(def.name().to_string(), position);
            assert!(
                previous.is_none(),
                "two definitions are named `{}`",
                def.name()
            );
        }
        Table { defs, by_name }
    }

    /// How many definitions the table holds.
    pub fn len(&self) -> usize {
        self.defs.len()
    }

    /// Whether the table holds nothing.
    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    /// The definition at this position, if there is one.
    pub fn get(&self, position: usize) -> Option<&D> {
        self.defs.get(position)
    }

    /// The position of the definition with this name, if there is one.
    pub fn position_of(&self, name: &str) -> Option<usize> {
        self.by_name.get(name).copied()
    }

    /// Every definition, in position order.
    pub fn iter(&self) -> impl Iterator<Item = &D> {
        self.defs.iter()
    }
}
