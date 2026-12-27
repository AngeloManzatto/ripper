//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashSet;

use crate::ripper::core::position::Position;

use crate::ripper::world::change::RelocationChange;
use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::{EntityId, LevelId};

use crate::ripper::world::world::{
    PlacementError,
    World,
};

use super::placement::resolve_placement_footprint;

//-----------------------------------------------------
// RelocationProjectionError
//-----------------------------------------------------

/// Indicates that a candidate relocation could not
/// be spatially projected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelocationProjectionError {
    UnknownEntity(EntityId),

    MissingLocation(EntityId),

    StaleOrigin {
        entity_id: EntityId,
        expected: Location,
        actual: Location,
    },

    MissingIndexedFootprint(EntityId),

    IndexedLevelMismatch {
        entity_id: EntityId,
        expected: LevelId,
        actual: LevelId,
    },

    InvalidDestination(PlacementError),
}

//-----------------------------------------------------
// RelocationProjection
//-----------------------------------------------------

/// Describes the current and projected solid footprints
/// associated with a candidate entity relocation.
///
/// Borrows the current footprint from the spatial index
/// and owns the calculated destination footprint.
///
/// Does not authorize or execute the relocation.
#[derive(Debug, PartialEq, Eq)]
pub struct RelocationProjection<'a> {
    change: RelocationChange,
    origin_cells: &'a [Position],
    destination_cells: Vec<Position>,
}

//-----------------------------------------------------
// RelocationProjection impl
//-----------------------------------------------------

impl<'a> RelocationProjection<'a> {
    /// Returns the candidate relocation.
    pub const fn change(&self) -> &RelocationChange {
        &self.change
    }

    /// Returns the currently indexed solid cells.
    pub fn origin_cells(&self) -> &[Position] {
        self.origin_cells
    }

    /// Returns the projected destination solid cells.
    pub fn destination_cells(&self) -> &[Position] {
        &self.destination_cells
    }

    /// Calculates the solid occupancy differences between
    /// the current and projected footprints.
    ///
    /// Preserves footprint iteration order within each
    /// collection and distinguishes different levels.
    ///
    /// Does not apply collision policies.
    pub fn occupancy_delta(&self) -> RelocationOccupancyDelta {
        let origin_level = self.change.origin().level_id();

        let destination_level =
            self.change.destination().level_id();

        let mut delta = RelocationOccupancyDelta {
            entity_id: self.change.entity_id(),
            vacated: Vec::new(),
            retained: Vec::new(),
            newly_occupied: Vec::new(),
        };

        if origin_level != destination_level {
            delta.vacated.extend(
                self.origin_cells.iter().map(|&position| {
                    Location::new(origin_level, position)
                }),
            );

            delta.newly_occupied.extend(
                self.destination_cells.iter().map(|&position| {
                    Location::new(destination_level, position)
                }),
            );

            return delta;
        }

        let mut remaining: HashSet<Position> = self
            .destination_cells
            .iter()
            .copied()
            .collect();

        for &position in self.origin_cells {
            let location = Location::new(
                origin_level,
                position,
            );

            if remaining.remove(&position) {
                delta.retained.push(location);
            } else {
                delta.vacated.push(location);
            }
        }

        for &position in &self.destination_cells {
            if remaining.contains(&position) {
                delta.newly_occupied.push(
                    Location::new(
                        destination_level,
                        position,
                    ),
                );
            }
        }

        delta
    }
}

//-----------------------------------------------------
// RelocationOccupancyDelta
//-----------------------------------------------------

/// Describes the changes in solid occupancy membership
/// associated with a proposed entity relocation.
///
/// Vacated cells may still contain other entities.
/// Retained cells remain occupied by the same entity.
/// Newly occupied cells may already contain entities.
///
/// Does not modify the spatial index.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RelocationOccupancyDelta {
    entity_id: EntityId,
    vacated: Vec<Location>,
    retained: Vec<Location>,
    newly_occupied: Vec<Location>,
}

//-----------------------------------------------------
// RelocationOccupancyDelta impl
//-----------------------------------------------------

impl RelocationOccupancyDelta {
    /// Returns the affected entity identity.
    pub const fn entity_id(&self) -> EntityId {
        self.entity_id
    }

    /// Returns cells the entity would no longer occupy.
    pub fn vacated(&self) -> &[Location] {
        &self.vacated
    }

    /// Returns cells the entity would continue occupying.
    pub fn retained(&self) -> &[Location] {
        &self.retained
    }

    /// Returns cells the entity would begin occupying.
    pub fn newly_occupied(&self) -> &[Location] {
        &self.newly_occupied
    }
}

//-----------------------------------------------------
// project_relocation
//-----------------------------------------------------

/// Projects the spatial footprint of a candidate
/// relocation against the current world.
///
/// Validates entity identity, original location,
/// indexed footprint availability and destination
/// placement geometry.
///
/// Does not evaluate collision policies or modify
/// the world.
pub fn project_relocation(
    world: &World,
    change: RelocationChange,
) -> Result<
    RelocationProjection<'_>,
    RelocationProjectionError,
> {
    let entity_id = change.entity_id();

    let entity = world
        .get_entity(entity_id)
        .ok_or(
            RelocationProjectionError::UnknownEntity(
                entity_id,
            ),
        )?;

    let actual = world
        .get_component::<Location>(entity_id)
        .copied()
        .ok_or(
            RelocationProjectionError::MissingLocation(
                entity_id,
            ),
        )?;

    if actual != change.origin() {
        return Err(
            RelocationProjectionError::StaleOrigin {
                entity_id,
                expected: change.origin(),
                actual,
            },
        );
    }

    let (indexed_level, origin_cells) = world
        .solid_index()
        .footprint_of(entity_id)
        .ok_or(
            RelocationProjectionError::MissingIndexedFootprint(
                entity_id,
            ),
        )?;

    if indexed_level != actual.level_id() {
        return Err(
            RelocationProjectionError::IndexedLevelMismatch {
                entity_id,
                expected: actual.level_id(),
                actual: indexed_level,
            },
        );
    }

    let destination_cells = resolve_placement_footprint(
        world,
        entity.def_id(),
        change.destination(),
    )
    .map_err(
        RelocationProjectionError::InvalidDestination,
    )?;

    Ok(RelocationProjection {
        change,
        origin_cells,
        destination_cells,
    })
}

