//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::simulation::StepPhase;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn simulation_step_begins_with_attempt_selection() {
    assert_eq!(
        StepPhase::FIRST,
        StepPhase::SelectAttempts
    );
}

#[test]
fn simulation_step_preserves_processing_phase_order() {
    assert_eq!(
        StepPhase::SelectAttempts.next(),
        Some(StepPhase::ResolveActions)
    );

    assert_eq!(
        StepPhase::ResolveActions.next(),
        Some(StepPhase::PrepareActions)
    );

    assert_eq!(
        StepPhase::PrepareActions.next(),
        Some(StepPhase::PlanTransitions)
    );

    assert_eq!(
        StepPhase::PlanTransitions.next(),
        Some(StepPhase::CommitStep)
    );
}

#[test]
fn simulation_commit_is_terminal_phase() {
    assert_eq!(
        StepPhase::CommitStep.next(),
        None
    );
}