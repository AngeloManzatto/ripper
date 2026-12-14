//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::content::Registry;
use crate::ripper::content::ids::EntityDefId;

use crate::ripper::core::namespace::{
    AuthorityId,
    NamespaceAuthority,
};
use crate::ripper::core::position::Position;

use crate::ripper::ecs::component_stores::ComponentStores;

use crate::ripper::world::components::location::Location;
use crate::ripper::world::entity::Entity;
use crate::ripper::world::entity_store::EntityStore;
use crate::ripper::world::level_store::LevelStore;
use crate::ripper::world::ids::{EntityId, LevelId};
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
// SpawnError
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnError {
    InvalidPlacement(PlacementError),
    IdentityExhausted,
}

//-----------------------------------------------------
// PlacementError
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementError {
    UnknownLevel(LevelId),

    PositionOutOfBounds {
        level_id: LevelId,
        position: Position,
    },

    UnknownEntityDefinition(EntityDefId),
}

//-----------------------------------------------------
// LevelRemoveError
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelRemoveError {
    UnknownLevel(LevelId),
    OccupiedLevel(LevelId),
}

//-----------------------------------------------------
// World
//-----------------------------------------------------

pub struct World {
    registry: Arc<Registry>,
    authority: NamespaceAuthority,
    levels: LevelStore,
    entities: EntityStore,
    components: ComponentStores<Entity>,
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

        let mut components = ComponentStores::<Entity>::new();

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

    /// Removes an existing, unoccupied level.
    ///
    /// Occupied levels cannot be removed.
    /// Rejected requests leave the world unchanged.
    pub fn remove_level(
        &mut self,
        id: LevelId,
    ) -> Result<Level, LevelRemoveError> {
        if !self.levels.contains(id) {
            return Err(LevelRemoveError::UnknownLevel(id));
        }

        if self.entities_on_level(id).next().is_some() {
            return Err(LevelRemoveError::OccupiedLevel(id));
        }

        self.levels
            .remove(id)
            .ok_or(LevelRemoveError::UnknownLevel(id))
    }
        
}

//-----------------------------------------------------
// World validation
//-----------------------------------------------------

impl World {

    /// Resolves a valid destination level for placement.
    ///
    /// Does not validate coordinates or collision rules.
    pub fn validate_placement_level(
        &self,
        level_id: LevelId,
    ) -> Result<&Level, PlacementError> {
        self.get_level(level_id)
            .ok_or(PlacementError::UnknownLevel(level_id))
    }

    /// Validates level existence and anchor boundaries.
    ///
    /// Does not validate collision, terrain walkability
    /// or the entity's complete spatial footprint.
    pub fn validate_location(
        &self,
        location: Location,
    ) -> Result<(), PlacementError> {
        let level_id = location.level_id();
        let position = location.position();

        let level = self.validate_placement_level(level_id)?;

        if !level.terrain().in_bounds(position) {
            return Err(
                PlacementError::PositionOutOfBounds {
                    level_id,
                    position,
                }
            );
        }

        Ok(())
    }

    /// Validates that an entity definition exists in the
    /// world's content registry.
    pub fn validate_entity_definition(
        &self,
        def_id: EntityDefId,
    ) -> Result<(), PlacementError> {
        self.registry()
            .try_get(def_id)
            .map(|_| ())
            .ok_or(PlacementError::UnknownEntityDefinition(def_id))
    }
        
}

//-----------------------------------------------------
// World Entity Lifecycle
//-----------------------------------------------------

impl World {
    /// Creates an entity and attaches its initial location.
    ///
    /// Invalid placement requests leave the world unchanged.
    pub fn spawn_entity(
        &mut self,
        def_id: EntityDefId,
        location: Location,
    ) -> Result<EntityId, SpawnError> {
        self.validate_entity_definition(def_id)
            .map_err(SpawnError::InvalidPlacement)?;

        self.validate_location(location)
            .map_err(SpawnError::InvalidPlacement)?;

        let locations = self.components
            .get_store_mut::<Location>()
            .expect("Location component store must be registered");

        let entity = Entity::new(def_id);

        let id = self.entities
            .insert(entity)
            .map_err(|_| SpawnError::IdentityExhausted)?;

        assert!(
            locations.attach(id, location).is_ok(),
            "new entity identity already has a Location component"
        );

        Ok(id)
    }

    /// Removes an existing entity and all of its
    /// attached components.
    ///
    /// Returns None if the entity does not exist
    /// in this world.
    pub fn despawn_entity(
        &mut self,
        id: EntityId,
    ) -> Option<Entity> {
        let entity = self.entities.remove(id)?;

        self.components.remove_all(id);

        Some(entity)
    }

    /// Returns an immutable reference to an existing entity.
    ///
    /// Returns None for unknown, stale or foreign identities.
    pub fn get_entity(
        &self,
        id: EntityId,
    ) -> Option<&Entity> {
        self.entities.get(id)
    }
    
}

//-----------------------------------------------------
// World Spatial Queries
//-----------------------------------------------------

impl World {
    /// Iterates over entities located on the given level.
    ///
    /// Returns an empty iterator if no entities are
    /// located on that level.
    pub fn entities_on_level(
        &self,
        level_id: LevelId,
    ) -> impl Iterator<Item = (EntityId, &Location)> + '_ {
        self.query::<Location>()
            .filter(move |(_, location)| {
                location.level_id() == level_id
            })
    }

    /// Iterates over entities anchored at the given location.
    ///
    /// This query considers anchor positions only,
    /// not entity footprints or collision boundaries.
    pub fn entities_at_anchor(
        &self,
        anchor: Location,
    ) -> impl Iterator<Item = (EntityId, &Location)> + '_ {
        self.entities_on_level(anchor.level_id())
            .filter(move |(_, location)| {
                location.position() == anchor.position()
            })
    }
}

//-----------------------------------------------------
// World Component Queries
//-----------------------------------------------------

impl World {

    /// Returns a component associated with an existing entity.
    ///
    /// Returns None if the entity does not exist, the component
    /// type is not registered, or the entity has no such component.
    pub fn get_component<C: 'static>(
        &self,
        id: EntityId,
    ) -> Option<&C> {
        if !self.entities.contains(id) {
            return None;
        }

        self.components
            .get_store::<C>()?
            .get(id)
    }

    /// Iterates over existing entities possessing
    /// a component of the requested type.
    ///
    /// Returns an empty iterator if the component
    /// type is not registered.
    pub fn query<C: 'static>(
        &self,
    ) -> impl Iterator<Item = (EntityId, &C)> + '_ {
        self.components
            .get_store::<C>()
            .into_iter()
            .flat_map(|store| store.iter())
            .filter(move |(id, _)| self.entities.contains(*id))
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

