//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;

use crate::ripper::world::components::location::Location;
use crate::ripper::world::world::{PlacementError, World};

use super::footprint::{
    solid_cells,
    validate_footprint_bounds,
};

use crate::ripper::world::ids::EntityId;

use super::collision::{
    terrain_obstructions,
    TerrainObstruction,
    TerrainCollisionError,
    EntityOverlap,
    EntityOverlapError,
};

//-----------------------------------------------------
// PlacementAssessment
//-----------------------------------------------------

/// Describes the spatial consequences of placing an
/// entity definition at a proposed world location.
///
/// Contains the resolved solid footprint, non-walkable
/// terrain intersections and overlapping solid entities.
///
/// Represents a snapshot of the world at assessment time.
/// It does not authorize placement or modify world state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementAssessment {
    pub def_id: EntityDefId,
    pub location: Location,
    pub solid_cells: Vec<Position>,
    pub terrain_obstructions: Vec<TerrainObstruction>,
    pub entity_overlaps: Vec<EntityOverlap>,
}

//-----------------------------------------------------
// PlacementAssessmentError
//-----------------------------------------------------

/// Indicates that a proposed placement could not
/// be assessed successfully.
///
/// Ordinary terrain obstructions and entity overlaps
/// are assessment results, not errors.
#[derive(Debug)]
pub enum PlacementAssessmentError {
    InvalidPlacement(PlacementError),
    Terrain(TerrainCollisionError),
    EntityQuery(EntityOverlapError),
}

//-----------------------------------------------------
// Placement geometry
//-----------------------------------------------------

/// Resolves the solid footprint of an entity definition
/// at a proposed world location.
///
/// Validates the entity definition, destination level,
/// anchor position and solid footprint boundaries.
///
/// Returns solid cells in deterministic row-major order.
///
/// Does not evaluate terrain walkability, entity overlaps
/// or simulation-specific placement policies.
///
/// This operation does not modify the world.
pub fn resolve_placement_footprint(
    world: &World,
    def_id: EntityDefId,
    location: Location,
) -> Result<Vec<Position>, PlacementError> {
    let definition = world
        .registry()
        .try_get(def_id)
        .ok_or(
            PlacementError::UnknownEntityDefinition(def_id)
        )?;

    world.validate_location(location)?;

    let level_id = location.level_id();

    let level = world.validate_placement_level(level_id)?;

    let cells = solid_cells(
        location.position(),
        definition.collision(),
    )
    .map_err(PlacementError::InvalidFootprint)?;

    validate_footprint_bounds(&cells, level.terrain())
        .map_err(|error| {
            PlacementError::FootprintOutOfBounds {
                level_id,
                position: error.position,
            }
        })?;

    Ok(cells)
}

//-----------------------------------------------------
// Placement assessment
//-----------------------------------------------------

/// Assesses the spatial consequences of a proposed
/// entity placement without modifying the world.
///
/// Resolves and validates placement geometry before
/// collecting terrain obstructions and entity overlaps.
///
/// The optional excluded entity is ignored during
/// overlap detection, allowing the same operation
/// to support future movement assessments.
///
/// Does not apply simulation-specific placement
/// or movement policies.
pub fn assess_placement(
    world: &World,
    def_id: EntityDefId,
    location: Location,
    exclude: Option<EntityId>,
) -> Result<PlacementAssessment, PlacementAssessmentError> {
    let solid_cells = resolve_placement_footprint(
        world,
        def_id,
        location,
    )
    .map_err(PlacementAssessmentError::InvalidPlacement)?;

    let level = world
        .validate_placement_level(location.level_id())
        .map_err(PlacementAssessmentError::InvalidPlacement)?;

    let terrain_obstructions = terrain_obstructions(
        &solid_cells,
        level,
    )
    .map_err(PlacementAssessmentError::Terrain)?;

    let entity_overlaps = world
        .solid_overlaps(
            location.level_id(),
            &solid_cells,
            exclude,
        )
        .map_err(PlacementAssessmentError::EntityQuery)?;

    Ok(PlacementAssessment {
        def_id,
        location,
        solid_cells,
        terrain_obstructions,
        entity_overlaps,
    })
}