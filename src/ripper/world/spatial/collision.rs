//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashSet;
use std::collections::BTreeMap;

use super::index::SpatialIndex;
use crate::ripper::content::ids::{EntityDefId, TerrainDefId};

use crate::ripper::core::position::Position;

use crate::ripper::world::ids::{EntityId, LevelId};
use crate::ripper::world::level::Level;
use crate::ripper::world::world::World;

use super::footprint::{FootprintError, solid_cells};

//-----------------------------------------------------
// TerrainCollisionError
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerrainCollisionError {
    PositionOutOfBounds {
        position: Position,
    },

    UnknownTerrainDefinition {
        position: Position,
        def_id: TerrainDefId,
    },

    BlockedTerrain {
        position: Position,
        def_id: TerrainDefId,
    },
}

//-----------------------------------------------------
// EntityOverlapError
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityOverlapError {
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
}

//-----------------------------------------------------
// TerrainObstruction
//-----------------------------------------------------

/// Describes a candidate footprint cell that intersects
/// terrain marked as non-walkable.
///
/// Represents spatial information rather than a final
/// simulation decision about whether an entity may
/// occupy or traverse the cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerrainObstruction {
    pub position: Position,
    pub def_id: TerrainDefId,
}

//-----------------------------------------------------
// EntityOverlap
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntityOverlap {
    pub entity_id: EntityId,
    pub position: Position,
}

//-----------------------------------------------------
// Validate Terrain Collision
//-----------------------------------------------------

/// Validates that every solid footprint cell occupies
/// walkable terrain within the supplied level.
///
/// Returns the first failure in footprint order.
///
/// Does not validate entity collisions or modify
/// the level.
pub fn validate_terrain_collision(
    cells: &[Position],
    level: &Level,
) -> Result<(), TerrainCollisionError> {
    for &position in cells {
        let def_id = *level
            .terrain()
            .get(position)
            .ok_or(TerrainCollisionError::PositionOutOfBounds { position })?;

        let terrain = level
            .registry()
            .try_get(def_id)
            .ok_or(TerrainCollisionError::UnknownTerrainDefinition { position, def_id })?;

        if !terrain.walkable {
            return Err(TerrainCollisionError::BlockedTerrain { position, def_id });
        }
    }

    Ok(())
}

//-----------------------------------------------------
// First Solid Overlap
//-----------------------------------------------------

/// Returns the first position in the candidate
/// footprint that also belongs to the obstacle.
///
/// Both footprints must represent coordinates
/// within the same spatial coordinate system.
///
/// Preserves candidate iteration order.
/// Returns None when the footprints do not overlap.
pub fn first_solid_overlap(candidate: &[Position], obstacle: &[Position]) -> Option<Position> {
    if candidate.is_empty() || obstacle.is_empty() {
        return None;
    }

    let occupied: HashSet<Position> = obstacle.iter().copied().collect();

    candidate
        .iter()
        .copied()
        .find(|position| occupied.contains(position))
}

//-----------------------------------------------------
// Entity Overlaps
//-----------------------------------------------------

/// Returns entities whose solid footprints intersect
/// the candidate footprint on the specified level.
///
/// Reports one intersection position per entity.
///
/// An optionally excluded entity is ignored.
///
/// Does not decide whether overlaps are permitted,
/// validate terrain or modify the world.
pub fn entity_overlaps(
    world: &World,
    level_id: LevelId,
    candidate: &[Position],
    exclude: Option<EntityId>,
) -> Result<Vec<EntityOverlap>, EntityOverlapError> {
    if world.get_level(level_id).is_none() {
        return Err(EntityOverlapError::UnknownLevel(level_id));
    }

    let mut overlaps = Vec::new();

    if candidate.is_empty() {
        return Ok(overlaps);
    }

    for (entity_id, location) in world.entities_on_level(level_id) {
        if exclude == Some(entity_id) {
            continue;
        }

        let entity = world
            .get_entity(entity_id)
            .ok_or(EntityOverlapError::UnknownEntity(entity_id))?;

        let def_id = entity.def_id();

        let definition = world
            .registry()
            .try_get(def_id)
            .ok_or(EntityOverlapError::UnknownEntityDefinition { entity_id, def_id })?;

        let obstacle = solid_cells(location.position(), definition.collision())
            .map_err(|error| EntityOverlapError::InvalidFootprint { entity_id, error })?;

        if let Some(position) = first_solid_overlap(candidate, &obstacle) {
            overlaps.push(EntityOverlap {
                entity_id,
                position,
            });
        }
    }

    Ok(overlaps)
}

//-----------------------------------------------------
// Indexed Entity Overlaps
//-----------------------------------------------------

/// Returns entities whose indexed footprints overlap
/// the candidate footprint on the specified level.
///
/// Reports each entity once, preserving its first
/// overlapping position in candidate iteration order.
///
/// Results are returned in deterministic EntityId order.
///
/// Does not validate level existence, index freshness,
/// terrain or collision response policy.
pub fn indexed_entity_overlaps(
    index: &SpatialIndex,
    level_id: LevelId,
    candidate: &[Position],
    exclude: Option<EntityId>,
) -> Vec<EntityOverlap> {
    let mut overlaps: BTreeMap<EntityId, Position> =
        BTreeMap::new();

    for &position in candidate {
        for entity_id in index.entities_at(
            level_id,
            position,
        ) {
            if exclude == Some(entity_id) {
                continue;
            }

            overlaps.entry(entity_id)
                .or_insert(position);
        }
    }

    overlaps.into_iter()
        .map(|(entity_id, position)| {
            EntityOverlap {
                entity_id,
                position,
            }
        })
        .collect()
}

//-----------------------------------------------------
// Terrain obstruction enumeration
//-----------------------------------------------------

/// Enumerates non-walkable terrain intersecting
/// the supplied candidate cells.
///
/// Obstructions are returned in candidate order.
/// Repeated candidate positions are preserved.
///
/// Returns an error if a candidate position is outside
/// the level or references an unknown terrain definition.
///
/// Does not apply entity-specific movement policies.
pub fn terrain_obstructions(
    cells: &[Position],
    level: &Level,
) -> Result<Vec<TerrainObstruction>, TerrainCollisionError> {
    let mut obstructions = Vec::new();

    for &position in cells {
        match validate_terrain_collision(
            &[position],
            level,
        ) {
            Ok(()) => {}

            Err(TerrainCollisionError::BlockedTerrain {
                position,
                def_id,
            }) => {
                obstructions.push(TerrainObstruction {
                    position,
                    def_id,
                });
            }

            Err(error) => return Err(error),
        }
    }

    Ok(obstructions)
}