//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::ripper::content::Registry;
use crate::ripper::content::ids::EntityDefId;

use crate::ripper::core::namespace::{AuthorityId, NamespaceAuthority};
use crate::ripper::core::position::Position;

use crate::ripper::ecs::component_stores::ComponentStores;

use crate::ripper::world::components::location::Location;
use crate::ripper::world::entity::Entity;
use crate::ripper::world::entity_store::EntityStore;
use crate::ripper::world::ids::{EntityId, LevelId};
use crate::ripper::world::level::Level;
use crate::ripper::world::level_store::LevelStore;

use crate::ripper::world::spatial::footprint::FootprintError;

use crate::ripper::world::spatial::index::{SpatialIndex, SpatialIndexError};

use crate::ripper::world::spatial::collision::{
    EntityOverlap, EntityOverlapError, indexed_entity_overlaps,
};

use crate::ripper::world::spatial::placement::resolve_placement_footprint;

use crate::ripper::world::change::{
    WorldChange,
    WorldChangeTarget,
};

use crate::ripper::world::spatial::projection::{
    project_relocation,
    RelocationProjectionError,
};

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

/// Failure to construct or validate an entity's
/// proposed spatial placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementError {
    UnknownLevel(LevelId),

    PositionOutOfBounds {
        level_id: LevelId,
        position: Position,
    },

    UnknownEntityDefinition(EntityDefId),

    InvalidFootprint(FootprintError),

    /// A solid footprint cell extends outside its level.
    FootprintOutOfBounds {
        level_id: LevelId,
        position: Position,
    },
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
// RelocationError
//-----------------------------------------------------

/// Indicates that an existing entity could not be
/// relocated while preserving world invariants.
#[derive(Debug)]
pub enum RelocationError {
    /// The runtime entity does not exist in this world.
    UnknownEntity(EntityId),

    /// The entity has no associated Location component.
    MissingLocation(EntityId),

    /// The proposed destination geometry is invalid.
    InvalidPlacement(PlacementError),

    /// The derived spatial index could not be updated.
    IndexError(SpatialIndexError),
}

//-----------------------------------------------------
// WorldCommitError
//-----------------------------------------------------

/// Indicates that a proposed world change batch
/// failed structural validation before commitment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldCommitError {
    DuplicateWriteTarget(WorldChangeTarget),

    Projection {
        entity_id: EntityId,
        error: RelocationProjectionError,
    },
}

//-----------------------------------------------------
// World
//-----------------------------------------------------

/// Authoritative container of RIPPER runtime state.
///
/// Owns runtime levels, entities, component stores and
/// derived spatial indexes.
///
/// Coordinates entity lifecycle operations to preserve
/// consistency between its authoritative state and
/// supporting infrastructure.
pub struct World {
    registry: Arc<Registry>,
    authority: NamespaceAuthority,
    levels: LevelStore,
    entities: EntityStore,
    components: ComponentStores<Entity>,

    solid_index: SpatialIndex,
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
            solid_index: SpatialIndex::new(),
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

    /// Returns the derived solid occupancy index.
    ///
    /// The index is maintained by World lifecycle
    /// operations and must not be modified independently.
    pub fn solid_index(&self) -> &SpatialIndex {
        &self.solid_index
    }
}

//-----------------------------------------------------
// World level management
//-----------------------------------------------------

impl World {
    /// Inserts a level that shares this world's registry.
    ///
    /// Returns ownership of the level if insertion fails.
    pub fn add_level(&mut self, level: Level) -> Result<LevelId, LevelInsertError> {
        if !std::ptr::eq(self.registry(), level.registry()) {
            return Err(LevelInsertError::RegistryMismatch(level));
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
    pub fn remove_level(&mut self, id: LevelId) -> Result<Level, LevelRemoveError> {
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
    pub fn validate_placement_level(&self, level_id: LevelId) -> Result<&Level, PlacementError> {
        self.get_level(level_id)
            .ok_or(PlacementError::UnknownLevel(level_id))
    }

    /// Validates level existence and anchor boundaries.
    ///
    /// Does not validate collision, terrain walkability
    /// or the entity's complete spatial footprint.
    pub fn validate_location(&self, location: Location) -> Result<(), PlacementError> {
        let level_id = location.level_id();
        let position = location.position();

        let level = self.validate_placement_level(level_id)?;

        if !level.terrain().in_bounds(position) {
            return Err(PlacementError::PositionOutOfBounds { level_id, position });
        }

        Ok(())
    }

    /// Validates that an entity definition exists in the
    /// world's content registry.
    pub fn validate_entity_definition(&self, def_id: EntityDefId) -> Result<(), PlacementError> {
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
    /// Creates an entity and attaches its initial location
    /// while maintaining the derived spatial index.
    ///
    /// Validates the entity definition, destination level,
    /// anchor position and solid footprint boundaries.
    ///
    /// Does not enforce terrain or entity collision policies.
    ///
    /// Invalid placement requests leave the world unchanged.
    pub fn spawn_entity(
        &mut self,
        def_id: EntityDefId,
        location: Location,
    ) -> Result<EntityId, SpawnError> {
        let cells = resolve_placement_footprint(self, def_id, location)
            .map_err(SpawnError::InvalidPlacement)?;

        let locations = self
            .components
            .get_store_mut::<Location>()
            .expect("Location component store must be registered");

        let entity = Entity::new(def_id);

        let id = self
            .entities
            .insert(entity)
            .map_err(|_| SpawnError::IdentityExhausted)?;

        assert!(
            locations.attach(id, location).is_ok(),
            "new entity identity already has a Location component"
        );

        self.solid_index
            .insert(id, location.level_id(), &cells)
            .expect("new entity identity must not already be indexed");

        Ok(id)
    }

    /// Removes an entity, its associated components and
    /// its indexed solid footprint.
    ///
    /// Returns None for an unknown, retired or foreign
    /// entity identity without modifying world state.
    pub fn despawn_entity(&mut self, id: EntityId) -> Option<Entity> {
        let entity = self.entities.remove(id)?;

        self.components.remove_all(id);

        self.solid_index
            .remove(id)
            .expect("live entity must have an indexed footprint");

        Some(entity)
    }

    /// Returns an immutable reference to an existing entity.
    ///
    /// Returns None for unknown, stale or foreign identities.
    pub fn get_entity(&self, id: EntityId) -> Option<&Entity> {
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
            .filter(move |(_, location)| location.level_id() == level_id)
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
            .filter(move |(_, location)| location.position() == anchor.position())
    }

    /// Returns entities whose solid footprints overlap
    /// the candidate cells on the specified level.
    ///
    /// Each overlapping entity is returned once, together
    /// with its first overlapping candidate position.
    ///
    /// Results are ordered by entity identity.
    ///
    /// An optional entity identity can be excluded from
    /// the query, for example when evaluating its own
    /// proposed movement.
    ///
    /// This method detects spatial overlaps without
    /// applying collision or movement policies.
    ///
    /// Returns an error if the specified level does not
    /// exist in this world.
    pub fn solid_overlaps(
        &self,
        level_id: LevelId,
        candidate: &[Position],
        exclude: Option<EntityId>,
    ) -> Result<Vec<EntityOverlap>, EntityOverlapError> {
        if self.get_level(level_id).is_none() {
            return Err(EntityOverlapError::UnknownLevel(level_id));
        }

        Ok(indexed_entity_overlaps(
            &self.solid_index,
            level_id,
            candidate,
            exclude,
        ))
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
    pub fn get_component<C: 'static>(&self, id: EntityId) -> Option<&C> {
        if !self.entities.contains(id) {
            return None;
        }

        self.components.get_store::<C>()?.get(id)
    }

    /// Iterates over existing entities possessing
    /// a component of the requested type.
    ///
    /// Returns an empty iterator if the component
    /// type is not registered.
    pub fn query<C: 'static>(&self) -> impl Iterator<Item = (EntityId, &C)> + '_ {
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

        assert_ne!(level_namespace, entity_namespace,);

        assert_eq!(level_namespace.authority(), world.authority_id(),);

        assert_eq!(entity_namespace.authority(), world.authority_id(),);
    }

    #[test]
    fn world_registers_location_component_on_creation() {
        let registry = Arc::new(base_registry());

        let world = World::new(registry);

        assert!(world.components.is_registered::<Location>());

        let locations = world.components.get_store::<Location>().unwrap();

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

//-----------------------------------------------------
// World Spatial Mutations
//-----------------------------------------------------

impl World {
    /// Relocates an existing entity to a structurally
    /// valid destination.
    ///
    /// Preserves the entity identity and its other
    /// components while updating the authoritative
    /// Location and derived spatial index.
    ///
    /// Returns the entity's previous location.
    ///
    /// Does not enforce terrain walkability, entity
    /// overlap or simulation-specific movement policies.
    ///
    /// Rejected requests leave the world unchanged.
    pub fn relocate_entity(
        &mut self,
        id: EntityId,
        destination: Location,
    ) -> Result<Location, RelocationError> {
        let def_id = self
            .get_entity(id)
            .ok_or(RelocationError::UnknownEntity(id))?
            .def_id();

        let cells = resolve_placement_footprint(self, def_id, destination)
            .map_err(RelocationError::InvalidPlacement)?;

        let locations = self
            .components
            .get_store_mut::<Location>()
            .ok_or(RelocationError::MissingLocation(id))?;

        let location = locations
            .get_mut(id)
            .ok_or(RelocationError::MissingLocation(id))?;

        let previous = *location;

        self.solid_index
            .replace(id, destination.level_id(), &cells)
            .map_err(RelocationError::IndexError)?;

        *location = destination;

        Ok(previous)
    }

    /// Atomically commits a batch of world changes.
    ///
    /// Every change is structurally validated against
    /// the original world before any mutation occurs.
    ///
    /// Does not evaluate gameplay or collision policies.
    ///
    /// Validation failures leave the world unchanged.
    pub fn commit_changes<'a>(
        &mut self,
        changes: impl IntoIterator<Item = &'a WorldChange>,
    ) -> Result<(), WorldCommitError> {
        let mut targets = BTreeSet::new();
        let mut relocations = Vec::new();

        // Phase 1: Validate all candidate changes.
        for change in changes {
            for target in change.exclusive_write_targets() {
                if !targets.insert(target) {
                    return Err(
                        WorldCommitError::DuplicateWriteTarget(
                            target,
                        ),
                    );
                }
            }

            match change {
                WorldChange::RelocateEntity(relocation) => {
                    let projection = project_relocation(
                        self,
                        *relocation,
                    )
                    .map_err(|error| {
                        WorldCommitError::Projection {
                            entity_id: relocation.entity_id(),
                            error,
                        }
                    })?;

                    relocations.push((
                        *relocation,
                        projection.destination_cells().to_vec(),
                    ));
                }
            }
        }

        if relocations.is_empty() {
            return Ok(());
        }

        // Phase 2: Apply validated changes.
        let locations = self
            .components
            .get_store_mut::<Location>()
            .expect(
                "validated relocations require Location storage"
            );

        for (relocation, cells) in relocations {
            let entity_id = relocation.entity_id();
            let destination = relocation.destination();

            self.solid_index
                .replace(
                    entity_id,
                    destination.level_id(),
                    &cells,
                )
                .expect(
                    "validated entity must have indexed footprint"
                );

            *locations
                .get_mut(entity_id)
                .expect(
                    "validated entity must have Location"
                ) = destination;
        }

        Ok(())
    }

}

//-----------------------------------------------------
// White-box testing
//-----------------------------------------------------

#[test]
fn relocation_index_failure_preserves_location() {
    use crate::ripper::content::RegistryDefs;
    use crate::ripper::content::defs::entity::EntityDef;
    use crate::ripper::content::sprite::SpriteCell;
    use crate::ripper::core::grid::Grid;
    use crate::ripper::test_support::empty;

    let registry = Arc::new(Registry::new(RegistryDefs {
        terrains: vec![empty()],
        entities: vec![EntityDef::new(
            String::from("test:solid"),
            1,
            Grid::new(1, 1, SpriteCell::default()),
            Grid::new(1, 1, true),
        )],
        ..Default::default()
    }));

    let def_id = registry.id_of::<EntityDef>("test:solid").unwrap();

    let level = Level::from_layout("..", Arc::clone(&registry)).unwrap();

    let mut world = World::new(registry);
    let level_id = world.add_level(level).unwrap();

    let origin = Location::new(level_id, Position::new(0, 0));

    let entity = world.spawn_entity(def_id, origin).unwrap();

    // Deliberately violate the internal index invariant.
    world.solid_index.remove(entity).unwrap();

    let destination = Location::new(level_id, Position::new(0, 1));

    let result = world.relocate_entity(entity, destination);

    assert!(matches!(
        result,
        Err(
            RelocationError::IndexError(
                SpatialIndexError::NotIndexed(id)
            )
        ) if id == entity
    ));

    assert_eq!(world.get_component::<Location>(entity), Some(&origin));

    assert_eq!(world.entity_count(), 1);
    assert_eq!(world.location_count(), 1);
    assert!(!world.solid_index.contains_entity(entity));
    assert_eq!(world.solid_index.occupied_cell_count(), 0);
}

#[test]
fn relocation_preserves_unrelated_components() {
    use crate::ripper::content::RegistryDefs;
    use crate::ripper::content::defs::entity::EntityDef;
    use crate::ripper::content::sprite::SpriteCell;
    use crate::ripper::core::grid::Grid;
    use crate::ripper::test_support::empty;

    let registry = Arc::new(Registry::new(RegistryDefs {
        terrains: vec![empty()],
        entities: vec![EntityDef::new(
            String::from("test:solid"),
            1,
            Grid::new(1, 1, SpriteCell::default()),
            Grid::new(1, 1, true),
        )],
        ..Default::default()
    }));

    let def_id = registry.id_of::<EntityDef>("test:solid").unwrap();

    let level = Level::from_layout("..", Arc::clone(&registry)).unwrap();

    let mut world = World::new(registry);
    let level_id = world.add_level(level).unwrap();

    let entity = world
        .spawn_entity(def_id, Location::new(level_id, Position::new(0, 0)))
        .unwrap();

    // Register an arbitrary component type.
    assert!(world.components.register::<u32>());

    assert!(
        world
            .components
            .get_store_mut::<u32>()
            .unwrap()
            .attach(entity, 42)
            .is_ok()
    );

    let destination = Location::new(level_id, Position::new(0, 1));

    world.relocate_entity(entity, destination).unwrap();

    assert_eq!(world.get_component::<Location>(entity), Some(&destination));

    assert_eq!(world.get_component::<u32>(entity), Some(&42));

    assert_eq!(world.get_entity(entity).unwrap().def_id(), def_id);

    assert_eq!(world.entity_count(), 1);
}
