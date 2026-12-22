//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::{
    HashSet,
    HashMap,
    BTreeSet,
};

use crate::ripper::core::position::Position;
use crate::ripper::world::ids::{
    EntityId,
    LevelId,
};

use crate::ripper::content::ids::EntityDefId;

use crate::ripper::world::components::location::Location;
use crate::ripper::world::world::World;

use super::footprint::{
    solid_cells,
    FootprintError,
};

//-----------------------------------------------------
// IndexedFootprint
//-----------------------------------------------------

/// Reverse-index record containing the level and
/// unique positions indexed for an individual entity.
///
/// Cell order preserves the first occurrence of each
/// position supplied during insertion or replacement.
#[derive(Debug, PartialEq, Eq)]
struct IndexedFootprint {
    level_id: LevelId,
    cells: Vec<Position>,
}

//-----------------------------------------------------
// SpatialIndexError
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialIndexError {
    AlreadyIndexed(EntityId),
    NotIndexed(EntityId),
}

//-----------------------------------------------------
// SolidIndexBuildError
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolidIndexBuildError {
    UnknownLevel(LevelId),

    UnknownEntity(EntityId),

    UnknownEntityDefinition {
        entity_id: EntityId,
        def_id: EntityDefId,
    },

    InvalidFootprint {
        entity_id: EntityId,
        error: FootprintError,
    },

    MissingLocations {
        expected: usize,
        actual: usize,
    },

    IndexError(SpatialIndexError),
}

//-----------------------------------------------------
// SpatialIndex
//-----------------------------------------------------

/// Bidirectional spatial index of runtime entities.
///
/// Maps level positions to ordered entity occupants
/// and entity identities to their indexed footprints.
///
/// Stores derived spatial information rather than
/// authoritative entity locations.
///
/// Does not define collision rules or validate world
/// membership and terrain constraints.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SpatialIndex {
    occupants: HashMap<
        (LevelId, Position),
        BTreeSet<EntityId>,
    >,

    footprints: HashMap<
        EntityId,
        IndexedFootprint,
    >,
}

//-----------------------------------------------------
// SpatialIndex impl
//-----------------------------------------------------

impl SpatialIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn entity_count(&self) -> usize {
        self.footprints.len()
    }

    pub fn occupied_cell_count(&self) -> usize {
        self.occupants.len()
    }

    pub fn contains_entity(
        &self,
        entity_id: EntityId,
    ) -> bool {
        self.footprints.contains_key(&entity_id)
    }

    /// Returns the indexed footprint of an entity.
    pub fn footprint_of(
        &self,
        entity_id: EntityId,
    ) -> Option<(LevelId, &[Position])> {
        self.footprints
            .get(&entity_id)
            .map(|footprint| {
                (
                    footprint.level_id,
                    footprint.cells.as_slice(),
                )
            })
    }
}

//-----------------------------------------------------
// SpatialIndex insertion
//-----------------------------------------------------

impl SpatialIndex {
    /// Inserts an entity footprint.
    ///
    /// Duplicate cells are stored only once.
    /// Multiple entities may occupy the same cell.
    /// An already indexed entity is rejected without
    /// modifying the index.
    ///
    /// Does not validate world membership, level bounds,
    /// terrain or collision policy.
    pub fn insert(
        &mut self,
        entity_id: EntityId,
        level_id: LevelId,
        cells: &[Position],
    ) -> Result<(), SpatialIndexError> {
        if self.contains_entity(entity_id) {
            return Err(
                SpatialIndexError::AlreadyIndexed(entity_id)
            );
        }

        let mut unique_cells = Vec::new();

        for &position in cells {
            let occupants = self.occupants
                .entry((level_id, position))
                .or_default();

            if occupants.insert(entity_id) {
                unique_cells.push(position);
            }
        }

        self.footprints.insert(
            entity_id,
            IndexedFootprint {
                level_id,
                cells: unique_cells,
            },
        );

        Ok(())
    }
}

//-----------------------------------------------------
// SpatialIndex queries
//-----------------------------------------------------

impl SpatialIndex {
    /// Returns entities occupying the specified cell,
    /// in deterministic EntityId order.
    pub fn entities_at(
        &self,
        level_id: LevelId,
        position: Position,
    ) -> impl Iterator<Item = EntityId> + '_ {
        self.occupants
            .get(&(level_id, position))
            .into_iter()
            .flat_map(|entities| {
                entities.iter().copied()
            })
    }
}

//-----------------------------------------------------
// SpatialIndex internal helpers
//-----------------------------------------------------

impl SpatialIndex {
    fn remove_cell_occupant(
        &mut self,
        entity_id: EntityId,
        level_id: LevelId,
        position: Position,
    ) {
        let key = (level_id, position);

        let remove_cell = {
            let occupants = self.occupants
                .get_mut(&key)
                .expect(
                    "indexed footprint cell must exist"
                );

            assert!(
                occupants.remove(&entity_id),
                "indexed footprint must contain entity"
            );

            occupants.is_empty()
        };

        if remove_cell {
            self.occupants.remove(&key);
        }
    }
}

//-----------------------------------------------------
// SpatialIndex removal
//-----------------------------------------------------

impl SpatialIndex {
    /// Removes an entity footprint from both indexes.
    ///
    /// Unknown entities are rejected without modifying
    /// the index.
    pub fn remove(
        &mut self,
        entity_id: EntityId,
    ) -> Result<(), SpatialIndexError> {
        let footprint = self.footprints
            .remove(&entity_id)
            .ok_or(
                SpatialIndexError::NotIndexed(entity_id)
            )?;

        for position in footprint.cells {
            self.remove_cell_occupant(
                entity_id,
                footprint.level_id,
                position,
            );
        }

        Ok(())
    }
}

//-----------------------------------------------------
// SpatialIndex replacement
//-----------------------------------------------------

impl SpatialIndex {
    /// Replaces an existing indexed footprint.
    ///
    /// Only changed cell memberships are updated.
    /// Duplicate positions are normalized while
    /// preserving their first occurrence.
    ///
    /// Unknown entities are rejected without modifying
    /// the index.
    ///
    /// Does not validate world membership, terrain,
    /// level bounds or collision policy.
    pub fn replace(
        &mut self,
        entity_id: EntityId,
        level_id: LevelId,
        cells: &[Position],
    ) -> Result<(), SpatialIndexError> {
        let old = self.footprints
            .remove(&entity_id)
            .ok_or(
                SpatialIndexError::NotIndexed(entity_id)
            )?;

        let old_positions: HashSet<Position> =
            old.cells.iter().copied().collect();

        let mut new_positions = HashSet::new();
        let mut unique_cells = Vec::new();

        for &position in cells {
            if new_positions.insert(position) {
                unique_cells.push(position);
            }
        }

        let same_level = old.level_id == level_id;

        // Remove cells no longer occupied.
        for &position in &old.cells {
            if !same_level ||
                !new_positions.contains(&position)
            {
                self.remove_cell_occupant(
                    entity_id,
                    old.level_id,
                    position,
                );
            }
        }

        // Insert newly occupied cells.
        for &position in &unique_cells {
            if !same_level ||
                !old_positions.contains(&position)
            {
                let occupants = self.occupants
                    .entry((level_id, position))
                    .or_default();

                assert!(
                    occupants.insert(entity_id),
                    "new footprint cell already contains entity"
                );
            }
        }

        // Update the reverse index.
        self.footprints.insert(
            entity_id,
            IndexedFootprint {
                level_id,
                cells: unique_cells,
            },
        );

        Ok(())
    }
}

//-----------------------------------------------------
// Build Solid Index
//-----------------------------------------------------

/// Constructs a spatial index from the world's current
/// entity locations and solid collision footprints.
///
/// Entities with empty solid footprints are registered
/// without occupying any cells.
///
/// Does not modify the world or enforce collision
/// response policies.
pub fn build_solid_index(
    world: &World,
) -> Result<SpatialIndex, SolidIndexBuildError> {
    let mut index = SpatialIndex::new();

    for (entity_id, location) in
        world.query::<Location>()
    {
        let level_id = location.level_id();

        if world.get_level(level_id).is_none() {
            return Err(
                SolidIndexBuildError::UnknownLevel(level_id)
            );
        }

        let entity = world.get_entity(entity_id)
            .ok_or(
                SolidIndexBuildError::UnknownEntity(
                    entity_id
                )
            )?;

        let def_id = entity.def_id();

        let definition = world.registry()
            .try_get(def_id)
            .ok_or(
                SolidIndexBuildError::UnknownEntityDefinition {
                    entity_id,
                    def_id,
                }
            )?;

        let cells = solid_cells(
            location.position(),
            definition.collision(),
        ).map_err(|error| {
            SolidIndexBuildError::InvalidFootprint {
                entity_id,
                error,
            }
        })?;

        index.insert(
            entity_id,
            level_id,
            &cells,
        ).map_err(SolidIndexBuildError::IndexError)?;
    }

    if index.entity_count() != world.entity_count() {
        return Err(
            SolidIndexBuildError::MissingLocations {
                expected: world.entity_count(),
                actual: index.entity_count(),
            }
        );
    }

    Ok(index)
}