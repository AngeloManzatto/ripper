//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::EntityId;
use crate::ripper::world::world::World;

use super::placement::{
    assess_placement,
    PlacementAssessment,
    PlacementAssessmentError,
};

use crate::ripper::core::position::Offset;

//-----------------------------------------------------
// MovementAssessment
//-----------------------------------------------------

/// Describes the spatial consequences of moving an
/// existing runtime entity to a proposed destination.
///
/// Associates the entity's current location with its
/// destination placement assessment.
///
/// Does not authorize, execute or guarantee the movement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovementAssessment {
    pub entity_id: EntityId,
    pub origin: Location,
    pub destination: PlacementAssessment,
}

//-----------------------------------------------------
// MovementAssessmentError
//-----------------------------------------------------

/// Indicates that a proposed movement could not
/// be assessed successfully.
#[derive(Debug)]
pub enum MovementAssessmentError {
    /// The runtime entity does not exist in this world.
    UnknownEntity(EntityId),

    /// The entity exists but has no Location component.
    MissingLocation(EntityId),

    /// The proposed destination could not be assessed.
    InvalidDestination(PlacementAssessmentError),

    /// Applying an offset produces a position that cannot
    /// be represented by the coordinate system.
    UnrepresentableDestination {
        origin: Location,
        offset: Offset,
    },
}

//-----------------------------------------------------
// Shared movement assessment
//-----------------------------------------------------

/// Resolves an entity and evaluates a destination
/// derived from its current location.
fn assess_movement_with_destination(
    world: &World,
    entity_id: EntityId,
    resolve_destination: impl FnOnce(Location)
        -> Result<Location, MovementAssessmentError>,
) -> Result<MovementAssessment, MovementAssessmentError> {
    let entity = world
        .get_entity(entity_id)
        .ok_or(
            MovementAssessmentError::UnknownEntity(entity_id)
        )?;

    let origin = world
        .get_component::<Location>(entity_id)
        .copied()
        .ok_or(
            MovementAssessmentError::MissingLocation(entity_id)
        )?;

    let destination = resolve_destination(origin)?;

    let assessment = assess_placement(
        world,
        entity.def_id(),
        destination,
        Some(entity_id),
    )
    .map_err(MovementAssessmentError::InvalidDestination)?;

    Ok(MovementAssessment {
        entity_id,
        origin,
        destination: assessment,
    })
}

//-----------------------------------------------------
// Absolute movement assessment
//-----------------------------------------------------

/// Assesses moving an existing entity to an absolute
/// destination without modifying the world.
///
/// Evaluates destination occupancy only, without
/// applying movement or level-transition policies.
pub fn assess_movement(
    world: &World,
    entity_id: EntityId,
    destination: Location,
) -> Result<MovementAssessment, MovementAssessmentError> {
    assess_movement_with_destination(
        world,
        entity_id,
        |_| Ok(destination),
    )
}

//-----------------------------------------------------
// Relative movement assessment
//-----------------------------------------------------

/// Assesses moving an existing entity by a relative
/// offset from its current anchor position.
///
/// The destination remains on the entity's current level.
/// Offset arithmetic is checked before spatial assessment.
///
/// Does not modify the world, validate intermediate
/// positions or apply movement policies.
pub fn assess_relative_movement(
    world: &World,
    entity_id: EntityId,
    offset: Offset,
) -> Result<MovementAssessment, MovementAssessmentError> {
    assess_movement_with_destination(
        world,
        entity_id,
        |origin| {
            let position = origin.position()
                .offset(offset)
                .ok_or(
                    MovementAssessmentError::UnrepresentableDestination {
                        origin,
                        offset,
                    }
                )?;

            Ok(Location::new(
                origin.level_id(),
                position,
            ))
        },
    )
}