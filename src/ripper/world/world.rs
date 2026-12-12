//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::content::Registry;

use crate::ripper::core::namespace::{
    AuthorityId,
    NamespaceAuthority,
};

use crate::ripper::ecs::component_registry::ComponentRegistry;

use crate::ripper::world::components::location::Location;
use crate::ripper::world::entity::Entity;
use crate::ripper::world::entity_store::EntityStore;
use crate::ripper::world::level_store::LevelStore;
use crate::ripper::world::ids::LevelId;
use crate::ripper::world::level::Level;

//-----------------------------------------------------
// LevelInsertError
//-----------------------------------------------------

#[derive(Debug)]
pub enum LevelInsertError {
    RegistryMismatch(Level),
    IdentityExhausted(Level),
}

//-----------------------------------------------------
// World
//-----------------------------------------------------

pub struct World {
    registry: Arc<Registry>,
    authority: NamespaceAuthority,
    levels: LevelStore,
    entities: EntityStore,
    components: ComponentRegistry<Entity>,
}

//-----------------------------------------------------
// World impl
//-----------------------------------------------------

impl World {
    pub fn new(registry: Arc<Registry>) -> Self {
        let mut authority = NamespaceAuthority::new();

        let level_token = authority
            .allocate()
            .expect("fresh authority must allocate level namespace");

        let entity_token = authority
            .allocate()
            .expect("fresh authority must allocate entity namespace");

        let mut components = ComponentRegistry::<Entity>::new();

        assert!(
            components.register::<Location>(),
            "fresh component registry must register Location"
        );

        Self {
            registry,
            authority,
            levels: LevelStore::new(level_token),
            entities: EntityStore::new(entity_token),
            components,
        }
    }

    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    pub fn authority_id(&self) -> AuthorityId {
        self.authority.id()
    }

    pub fn level_count(&self) -> usize {
        self.levels.len()
    }

    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    pub fn location_count(&self) -> usize {
        self.components
            .get_store::<Location>()
            .expect("Location component type must be registered")
            .len()
    }
}

//-----------------------------------------------------
// World level management
//-----------------------------------------------------

impl World {

    /// Inserts a level that shares this world's registry.
    ///
    /// Returns ownership of the level if insertion fails.
    pub fn add_level(
        &mut self,
        level: Level,
    ) -> Result<LevelId, LevelInsertError> {
        if !std::ptr::eq(self.registry(), level.registry()) {
            return Err(
                LevelInsertError::RegistryMismatch(level)
            );
        }

        self.levels
            .insert(level)
            .map_err(LevelInsertError::IdentityExhausted)
    }

    /// Returns an immutable reference to an existing level.
    pub fn get_level(&self, id: LevelId) -> Option<&Level> {
        self.levels.get(id)
    }
        
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    use crate::ripper::test_support::base_registry;

    #[test]
    fn world_stores_have_independent_namespaces() {
        let registry = Arc::new(base_registry());

        let world = World::new(registry);

        let level_namespace = world.levels.namespace();
        let entity_namespace = world.entities.namespace();

        assert_ne!(
            level_namespace,
            entity_namespace,
        );

        assert_eq!(
            level_namespace.authority(),
            world.authority_id(),
        );

        assert_eq!(
            entity_namespace.authority(),
            world.authority_id(),
        );
    }

    #[test]
    fn world_registers_location_component_on_creation() {
        let registry = Arc::new(base_registry());

        let world = World::new(registry);

        assert!(
            world.components.is_registered::<Location>()
        );

        let locations = world.components
            .get_store::<Location>()
            .unwrap();

        assert!(locations.is_empty());
    }

    #[test]
    fn independent_worlds_have_independent_component_registries() {
        let registry = Arc::new(base_registry());

        let mut a = World::new(Arc::clone(&registry));
        let b = World::new(Arc::clone(&registry));

        assert!(a.components.register::<u32>());

        assert!(a.components.is_registered::<u32>());
        assert!(!b.components.is_registered::<u32>());

        assert!(a.components.is_registered::<Location>());
        assert!(b.components.is_registered::<Location>());
    }
}

