//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::any::{Any, TypeId};
use std::collections::HashMap;

use std::collections::hash_map::Entry;

use crate::ripper::core::runtime_id::RuntimeId;

use crate::ripper::ecs::component_store::ComponentStore;

//-----------------------------------------------------
// ErasedComponentStore
//-----------------------------------------------------

trait ErasedComponentStore<E: 'static>: Any {
    fn as_any(&self) -> &dyn Any;

    fn as_any_mut(&mut self) -> &mut dyn Any;

    fn remove_owner(&mut self, id: RuntimeId<E>) -> bool;
}

//-----------------------------------------------------
// ErasedComponentStore impl
//-----------------------------------------------------

impl<E: 'static, C: 'static> ErasedComponentStore<E>
    for ComponentStore<E, C>
{
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn remove_owner(&mut self, id: RuntimeId<E>) -> bool {
        self.remove(id).is_some()
    }
}

//-----------------------------------------------------
// ComponentRegistry
//-----------------------------------------------------

/// Manages component collections by their Rust type.
///
/// Each registered component type has its own storage.
pub struct ComponentRegistry<E: 'static> {
    stores: HashMap<TypeId, Box<dyn ErasedComponentStore<E>>>,
}

//-----------------------------------------------------
// ComponentRegistry impl
//-----------------------------------------------------

impl<E: 'static> ComponentRegistry<E> {
    pub fn new() -> Self {
        Self {
            stores: HashMap::new(),
        }
    }

    /// Returns the number of registered component types.
    pub fn len(&self) -> usize {
        self.stores.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stores.is_empty()
    }
}

//-----------------------------------------------------
// ComponentRegistry Default
//-----------------------------------------------------

impl<E: 'static> Default for ComponentRegistry<E> {
    fn default() -> Self {
        Self::new()
    }
}

//-----------------------------------------------------
// ComponentRegistry Register Component
//-----------------------------------------------------

impl<E: 'static> ComponentRegistry<E> {
    /// Registers a component type with an empty store.
    ///
    /// Returns false if the type is already registered.
    /// Existing component storage is never replaced.
    pub fn register<C: 'static>(&mut self) -> bool {
        let type_id = TypeId::of::<C>();

        match self.stores.entry(type_id) {
            Entry::Vacant(entry) => {
                entry.insert(
                    Box::new(ComponentStore::<E, C>::new())
                );

                true
            }

            Entry::Occupied(_) => false,
        }
    }

    /// Returns whether a component type is registered.
    pub fn is_registered<C: 'static>(&self) -> bool {
        self.stores.contains_key(&TypeId::of::<C>())
    }

    /// Removes all components associated with a runtime identity.
    ///
    /// Returns the number of removed components.
    /// Registered component types remain available.
    ///
    /// Component removal order across stores is unspecified.
    pub fn remove_all(&mut self, id: RuntimeId<E>) -> usize {
        let mut removed = 0;

        for store in self.stores.values_mut() {
            if store.remove_owner(id) {
                removed += 1;
            }
        }

        removed
    }

}

//-----------------------------------------------------
// ComponentRegistry Register Acessor
//-----------------------------------------------------

impl<E: 'static> ComponentRegistry<E> {
    /// Returns an immutable reference to the registered
    /// component store.
    ///
    /// Returns None if the component type is not registered.
    pub fn get_store<C: 'static>(
        &self,
    ) -> Option<&ComponentStore<E, C>> {
        let store = self.stores.get(&TypeId::of::<C>())?;

        Some(
            store
                .as_any()
                .downcast_ref::<ComponentStore<E, C>>()
                .expect("registered component store type mismatch")
        )
    }

    /// Returns a mutable reference to the registered
    /// component store.
    ///
    /// Returns None if the component type is not registered.
    pub fn get_store_mut<C: 'static>(
        &mut self,
    ) -> Option<&mut ComponentStore<E, C>> {
        let store = self.stores.get_mut(&TypeId::of::<C>())?;

        Some(
            store
                .as_any_mut()
                .downcast_mut::<ComponentStore<E, C>>()
                .expect("registered component store type mismatch")
        )
    }

}