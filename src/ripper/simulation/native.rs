//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::world::ids::EntityId;
use crate::ripper::world::world::World;

use crate::ripper::world::spatial::movement::{
    assess_relative_movement,
    MovementAssessment,
    MovementAssessmentError,
};

use super::plan::ActionPlanDecision;

use crate::ripper::world::change::{
    RelocationChange,
    WorldChange,
};

use super::movement_policy::{
    MovementPolicy,
    MovementPolicyDecision,
};

use crate::ripper::actions::{
    NativeAction,
    PreparedAction,
    PreparedOperation,
};

use super::preparation::PreparationBatch;

use super::planning::{
    plan_batch,
    PlanningBatch,
};

//-----------------------------------------------------
// NativeActionAssessment
//-----------------------------------------------------

/// Contains the runtime information obtained by
/// assessing a native action.
///
/// Does not represent authorization, execution or
/// commitment of the action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeActionAssessment {
    Wait {
        actor: EntityId,
    },

    Move(MovementAssessment),
}

//-----------------------------------------------------
// NativeActionAssessmentError
//-----------------------------------------------------

/// Indicates that a native action could not be assessed.
///
/// Assessment failures must be interpreted by the
/// simulation and do not automatically represent
/// gameplay rejections or internal engine failures.
#[derive(Debug)]
pub enum NativeActionAssessmentError {
    UnknownActor(EntityId),

    Movement(MovementAssessmentError),
}

//-----------------------------------------------------
// NativePlanningError
//-----------------------------------------------------

/// Indicates that a prepared action could not be
/// evaluated by the native action planner.
///
/// Gameplay rejection remains represented by
/// ActionPlanDecision::Rejected.
#[derive(Debug)]
pub enum NativePlanningError {
    NonNativeOperation,

    Assessment(NativeActionAssessmentError),
}

//-----------------------------------------------------
// assess_native_action
//-----------------------------------------------------

/// Assesses a native action against the current world.
///
/// Reuses existing world and spatial queries without
/// applying gameplay policies or modifying state.
pub fn assess_native_action(
    world: &World,
    actor: EntityId,
    action: &NativeAction,
) -> Result<
    NativeActionAssessment,
    NativeActionAssessmentError,
> {
    match action {
        NativeAction::Wait => {
            world
                .get_entity(actor)
                .ok_or(
                    NativeActionAssessmentError::UnknownActor(
                        actor,
                    ),
                )?;

            Ok(NativeActionAssessment::Wait {
                actor,
            })
        }

        NativeAction::Move { offset } => {
            assess_relative_movement(
                world,
                actor,
                *offset,
            )
            .map(NativeActionAssessment::Move)
            .map_err(|error| {
                match error {
                    MovementAssessmentError::UnknownEntity(id) => {
                        NativeActionAssessmentError::UnknownActor(id)
                    }

                    error => {
                        NativeActionAssessmentError::Movement(error)
                    }
                }
            })
        }
    }
}

//-----------------------------------------------------
// plan_wait
//-----------------------------------------------------

/// Proposes a wait operation for an existing actor.
///
/// Waiting does not directly require any world changes.
/// Additional gameplay consequences may be introduced
/// by simulation rules and systems.
///
/// Does not authorize or commit the action.
pub fn plan_wait(
    world: &World,
    actor: EntityId,
) -> Result<
    ActionPlanDecision,
    NativeActionAssessmentError,
> {
    assess_native_action(
        world,
        actor,
        &NativeAction::Wait,
    )?;

    Ok(ActionPlanDecision::Proposed(Vec::new()))
}

//-----------------------------------------------------
// propose_movement
//-----------------------------------------------------

/// Constructs candidate world changes from a movement
/// assessment.
///
/// Does not evaluate collision policies, authorize
/// movement or modify the world.
///
/// A movement with identical origin and destination
/// produces no relocation change.
pub fn propose_movement(
    assessment: &MovementAssessment,
) -> Vec<WorldChange> {
    match RelocationChange::new(
        assessment.entity_id,
        assessment.origin,
        assessment.destination.location,
    ) {
        Some(change) => {
            vec![WorldChange::RelocateEntity(change)]
        }

        None => Vec::new(),
    }
}

//-----------------------------------------------------
// plan_movement
//-----------------------------------------------------

/// Evaluates an existing movement assessment using
/// the supplied movement policy.
///
/// Produces candidate world changes when permitted,
/// or preserves the rejection generated by the policy.
///
/// Does not commit changes to the world.
///
/// The assessment must correspond to the supplied
/// world's current state.
pub fn plan_movement(
    world: &World,
    assessment: &MovementAssessment,
    policy: &dyn MovementPolicy,
) -> ActionPlanDecision {
    match policy.evaluate(world, assessment) {
        MovementPolicyDecision::Permit => {
            ActionPlanDecision::Proposed(
                propose_movement(assessment),
            )
        }

        MovementPolicyDecision::Reject(rejection) => {
            ActionPlanDecision::Rejected(rejection)
        }
    }
}

//-----------------------------------------------------
// plan_native_action
//-----------------------------------------------------

/// Evaluates a prepared native action against the world.
///
/// Uses the supplied movement policy when planning
/// movement operations.
///
/// Does not commit changes or finalize action outcomes.
pub fn plan_native_action(
    world: &World,
    action: &PreparedAction,
    movement_policy: &dyn MovementPolicy,
) -> Result<ActionPlanDecision, NativePlanningError> {

    let PreparedOperation::Native(native) =
        action.operation()
    else {
        return Err(
            NativePlanningError::NonNativeOperation,
        );
    };

    let assessment = match assess_native_action(
        world,
        action.actor(),
        native,
    ) {
        Ok(assessment) => assessment,

        Err(NativeActionAssessmentError::Movement(error)) => {
            if let NativeAction::Move { offset } = native {
                if let Some(rejection) =
                    movement_policy.reject_assessment_failure(
                        world,
                        action.actor(),
                        *offset,
                        &error,
                    )
                {
                    return Ok(
                        ActionPlanDecision::Rejected(rejection),
                    );
                }
            }

            return Err(
                NativePlanningError::Assessment(
                    NativeActionAssessmentError::Movement(error),
                ),
            );
        }

        Err(error) => {
            return Err(
                NativePlanningError::Assessment(error),
            );
        }
    };

    let decision = match assessment {
        NativeActionAssessment::Wait { .. } => {
            ActionPlanDecision::Proposed(Vec::new())
        }

        NativeActionAssessment::Move(movement) => {
            plan_movement(
                world,
                &movement,
                movement_policy,
            )
        }
    };

    Ok(decision)
}

//-----------------------------------------------------
// plan_native_batch
//-----------------------------------------------------

/// Evaluates prepared action attempts using the native
/// action planner.
///
/// Preserves attempt identities, target tick and earlier
/// pipeline failures.
///
/// Does not commit changes to the world.
pub fn plan_native_batch(
    world: &World,
    preparation: PreparationBatch,
    movement_policy: &dyn MovementPolicy,
) -> PlanningBatch<NativePlanningError> {
    plan_batch(
        preparation,
        |action| {
            plan_native_action(
                world,
                action,
                movement_policy,
            )
        },
    )
}