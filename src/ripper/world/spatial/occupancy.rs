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

}