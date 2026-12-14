//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use crate::ripper::core::runtime_id::RuntimeId;

//-----------------------------------------------------
// ComponentStore
//-----------------------------------------------------

/// Associates components with typed runtime identities.
///
/// Does not allocate identities or validate whether
/// the corresponding runtime objects exist.
///
/// Runtime identities of different owner types
/// cannot be used interchangeably.
///
/// Runtime identities of different owner types
/// cannot be used interchangeably.
///
/// ```compile_fail,E0308
/// use ripper::ripper::core::namespace::NamespaceAuthority;
/// use ripper::ripper::core::runtime_id::RuntimeId;
/// use ripper::ripper::ecs::component_store::ComponentStore;
///
/// struct Entity;
/// struct Level;
///
/// let mut authority = NamespaceAuthority::new();
/// let namespace = authority.allocate().unwrap().id();
///
/// let level_id = RuntimeId::<Level>::new(namespace, 0);
///
/// let mut components = ComponentStore::<Entity, u32>::new();
///
/// components.attach(level_id, 100);
/// ```
pub struct ComponentStore<E, C> {
    components: BTreeMap<RuntimeId<E>, C>,
}

//-----------------------------------------------------
// ComponentStore impl
//-----------------------------------------------------

impl<E, C> ComponentStore<E, C> {
    pub fn new() -> Self {
        Self {
            components: BTreeMap::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.components.len()
    }

    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
    }
}

//-----------------------------------------------------
// ComponentStore Default
//-----------------------------------------------------

impl<E, C> Default for ComponentStore<E, C> {
    fn default() -> Self {
        Self::new()
    }
}

//-----------------------------------------------------
// ComponentStore attach component
//-----------------------------------------------------

impl<E, C> ComponentStore<E, C> {

    /// Attaches a component to a runtime identity.
    ///
    /// If a component already exists for this identity,
    /// returns the provided component without replacing
    /// the existing one.
    pub fn attach(
        &mut self,
        id: RuntimeId<E>,
        component: C,
    ) -> Result<(), C> {
        match self.components.entry(id) {
            Entry::Vacant(entry) => {
                entry.insert(component);
                Ok(())
            }

            Entry::Occupied(_) => Err(component),
        }
    }

    /// Returns whether the identity has this component.
    pub fn contains(&self, id: RuntimeId<E>) -> bool {
        self.components.contains_key(&id)
    }

    /// Returns an immutable reference to the component.
    pub fn get(&self, id: RuntimeId<E>) -> Option<&C> {
        self.components.get(&id)
    }
}


//-----------------------------------------------------
// ComponentStore acessors
//-----------------------------------------------------

impl<E, C> ComponentStore<E, C> {
        /// Returns a mutable reference to the component.
    pub fn get_mut(
        &mut self,
        id: RuntimeId<E>,
    ) -> Option<&mut C> {
        self.components.get_mut(&id)
    }

    /// Removes a component and returns its ownership.
    ///
    /// Does not remove or retire the owning runtime identity.
    pub fn remove(&mut self, id: RuntimeId<E>) -> Option<C> {
        self.components.remove(&id)
    }

    /// Iterates over components in ascending identity order.
    pub fn iter(
        &self,
    ) -> impl Iterator<Item = (RuntimeId<E>, &C)> + '_ {
        self.components
            .iter()
            .map(|(&id, component)| (id, component))
    }

    /// Mutably iterates over components in ascending identity order.
    pub fn iter_mut(
        &mut self,
    ) -> impl Iterator<Item = (RuntimeId<E>, &mut C)> + '_ {
        self.components
            .iter_mut()
            .map(|(&id, component)| (id, component))
    }
}