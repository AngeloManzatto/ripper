//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::{
    BTreeSet,
    HashMap,
    HashSet,
};

use crate::ripper::world::change::RelocationChange;
use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::EntityId;
use crate::ripper::world::world::World;

use super::index::SpatialIndex;

use super::projection::{
    project_relocation,
    RelocationOccupancyDelta,
    RelocationProjectionError,
};

//-----------------------------------------------------
// ProjectedOccupancyError
//-----------------------------------------------------

/// Indicates that a collection of simultaneous
/// relocations could not be projected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectedOccupancyError {
    DuplicateRelocation(EntityId),

    Projection {
        entity_id: EntityId,
        error: RelocationProjectionError,
    },
}

//-----------------------------------------------------
// ProjectedOccupancy
//-----------------------------------------------------

/// Represents hypothetical solid occupancy using
/// a sparse overlay over an existing spatial index.
///
/// Unmodified cells are queried from the base index.
/// Modified cells contain projected occupant sets.
///
/// Does not modify the authoritative spatial index.
pub struct ProjectedOccupancy<'a> {
    base: &'a SpatialIndex,
    modified: HashMap<Location, BTreeSet<EntityId>>,
}

//-----------------------------------------------------
// ProjectedOccupancy impl
//-----------------------------------------------------

impl<'a> ProjectedOccupancy<'a> {
    /// Creates an empty occupancy overlay.
    pub fn new(base: &'a SpatialIndex) -> Self {
        Self {
            base,
            modified: HashMap::new(),
        }
    }

    /// Creates a projected occupancy overlay for
    /// an individual candidate relocation.
    pub fn from_relocation(
        world: &'a World,
        change: RelocationChange,
    ) -> Result<Self, RelocationProjectionError> {
        let mut occupancy = Self::new(
            world.solid_index(),
        );

        occupancy.apply_relocation(world, change)?;

        Ok(occupancy)
    }

    /// Projects an individual relocation against the
    /// original world and applies its occupancy delta.
    fn apply_relocation(
        &mut self,
        world: &World,
        change: RelocationChange,
    ) -> Result<(), RelocationProjectionError> {
        let projection = project_relocation(
            world,
            change,
        )?;

        let delta = projection.occupancy_delta();

        self.apply_delta(&delta);

        Ok(())
    }

    /// Returns the number of cells represented
    /// by the overlay.
    pub fn modified_cell_count(&self) -> usize {
        self.modified.len()
    }

    /// Returns the locations materialized by the
    /// occupancy overlay.
    ///
    /// Locations are ordered by level identity,
    /// row and column, independently of relocation
    /// submission order.
    ///
    /// Includes vacated and newly occupied cells.
    /// Does not include untouched cells or determine
    /// whether any occupancy is permitted by policy.
    pub fn modified_locations(&self) -> Vec<Location> {
        let mut locations: Vec<_> = self
            .modified
            .keys()
            .copied()
            .collect();

        locations.sort_unstable_by_key(|location| {
            (
                location.level_id(),
                location.position().row,
                location.position().col,
            )
        });

        locations
    }

    /// Returns materialized overlay locations containing
    /// multiple solid entities.
    ///
    /// Locations and occupants are returned in
    /// deterministic order.
    ///
    /// May include previously existing overlaps.
    /// Does not inspect untouched locations or determine
    /// whether shared occupancy is permitted.
    pub fn modified_overlaps(&self) -> Vec<ProjectedCellOverlap> {
        let mut overlaps = Vec::new();

        for location in self.modified_locations() {
            let occupants = &self.modified[&location];

            if occupants.len() > 1 {
                overlaps.push(ProjectedCellOverlap {
                    location,
                    occupants: occupants
                        .iter()
                        .copied()
                        .collect(),
                });
            }
        }

        overlaps
    }

    /// Classifies modified projected overlaps by
    /// comparing their occupants with the base index.
    ///
    /// Preserves deterministic location and entity
    /// ordering.
    ///
    /// Does not classify shared occupancy as legal
    /// or illegal.
    pub fn assess_modified_overlaps(
        &self,
    ) -> Vec<ProjectedCellOverlapAssessment> {
        self.modified_overlaps()
            .into_iter()
            .map(|overlap| {
                let location = overlap.location;

                let original: HashSet<_> = self
                    .base
                    .entities_at(
                        location.level_id(),
                        location.position(),
                    )
                    .collect();

                let (retained_occupants, entering_occupants) =
                    overlap
                        .occupants
                        .into_iter()
                        .partition(|entity_id| {
                            original.contains(entity_id)
                        });

                ProjectedCellOverlapAssessment {
                    location,
                    retained_occupants,
                    entering_occupants,
                }
            })
            .collect()
    }

    /// Returns projected occupants in deterministic
    /// entity identity order.
    pub fn entities_at(
        &self,
        location: Location,
    ) -> impl Iterator<Item = EntityId> + '_ {
        let modified = self.modified.get(&location);

        let original = modified.is_none().then(|| {
            self.base.entities_at(
                location.level_id(),
                location.position(),
            )
        });

        modified
            .into_iter()
            .flatten()
            .copied()
            .chain(original.into_iter().flatten())
    }
}

//-----------------------------------------------------
// ProjectedCellOverlap
//-----------------------------------------------------

/// Describes a projected location occupied by
/// multiple solid entities.
///
/// Represents spatial information, not a collision
/// policy violation or relocation rejection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedCellOverlap {
    pub location: Location,
    pub occupants: Vec<EntityId>,
}

//-----------------------------------------------------
// ProjectedCellOverlapAssessment
//-----------------------------------------------------

/// Classifies the occupants of a projected shared
/// location relative to the original spatial index.
///
/// Retained occupants already occupied the location.
/// Entering occupants would begin occupying it.
///
/// Does not evaluate collision policies or describe
/// overlaps that disappear entirely.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedCellOverlapAssessment {
    pub location: Location,
    pub retained_occupants: Vec<EntityId>,
    pub entering_occupants: Vec<EntityId>,
}

//-----------------------------------------------------
// ProjectedCellDependency
//-----------------------------------------------------

/// Describes a projected location where some
/// solid entities depart while others enter.
///
/// Represents potential relocation dependencies
/// between entering and vacating occupants.
///
/// Does not determine whether those dependencies
/// are mandatory under a simulation policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedCellDependency {
    pub location: Location,
    pub vacating_occupants: Vec<EntityId>,
    pub entering_occupants: Vec<EntityId>,
}

//-----------------------------------------------------
// ProjectedOccupancy internal helpers
//-----------------------------------------------------

impl<'a> ProjectedOccupancy<'a> {
    /// Materializes a cell in the overlay when it
    /// is first modified.
    fn occupants_mut(
        &mut self,
        location: Location,
    ) -> &mut BTreeSet<EntityId> {
        let base = self.base;

        self.modified
            .entry(location)
            .or_insert_with(|| {
                base.entities_at(
                    location.level_id(),
                    location.position(),
                )
                .collect()
            })
    }

    /// Applies an individual occupancy delta to the
    /// hypothetical overlay.
    fn apply_delta(
        &mut self,
        delta: &RelocationOccupancyDelta,
    ) {
        let entity_id = delta.entity_id();

        for &location in delta.vacated() {
            let removed = self
                .occupants_mut(location)
                .remove(&entity_id);

            debug_assert!(
                removed,
                "projected entity must occupy its origin cell"
            );
        }

        for &location in delta.newly_occupied() {
            let inserted = self
                .occupants_mut(location)
                .insert(entity_id);

            debug_assert!(
                inserted,
                "projected entity must not already occupy its new cell"
            );
        }
    }

    /// Creates a projected occupancy overlay for a
    /// collection of simultaneous relocations.
    ///
    /// All relocations are assessed against the same
    /// original world state.
    ///
    /// Each entity may appear only once.
    ///
    /// Does not enforce collision policies or modify
    /// the authoritative world.
    pub fn from_relocations(
        world: &'a World,
        changes: impl IntoIterator<Item = RelocationChange>,
    ) -> Result<Self, ProjectedOccupancyError> {
        let mut occupancy = Self::new(
            world.solid_index(),
        );

        let mut relocated = HashSet::new();

        for change in changes {
            let entity_id = change.entity_id();

            if !relocated.insert(entity_id) {
                return Err(
                    ProjectedOccupancyError::DuplicateRelocation(
                        entity_id,
                    ),
                );
            }

            occupancy
                .apply_relocation(world, change)
                .map_err(|error| {
                    ProjectedOccupancyError::Projection {
                        entity_id,
                        error,
                    }
                })?;
        }

        Ok(occupancy)
    }

    /// Returns locations where projected entering
    /// occupants replace vacating occupants.
    ///
    /// Compares the projected occupancy with the
    /// original spatial index.
    ///
    /// Locations and occupants are returned in
    /// deterministic order.
    ///
    /// Does not evaluate collision policies.
    pub fn relocation_dependencies(
        &self,
    ) -> Vec<ProjectedCellDependency> {
        let mut dependencies = Vec::new();

        for location in self.modified_locations() {
            let projected = &self.modified[&location];

            if projected.is_empty() {
                continue;
            }

            let original: BTreeSet<_> = self
                .base
                .entities_at(
                    location.level_id(),
                    location.position(),
                )
                .collect();

            let vacating_occupants: Vec<_> = original
                .difference(projected)
                .copied()
                .collect();

            if vacating_occupants.is_empty() {
                continue;
            }

            let entering_occupants: Vec<_> = projected
                .difference(&original)
                .copied()
                .collect();

            if entering_occupants.is_empty() {
                continue;
            }

            dependencies.push(ProjectedCellDependency {
                location,
                vacating_occupants,
                entering_occupants,
            });
        }

        dependencies
    }

}