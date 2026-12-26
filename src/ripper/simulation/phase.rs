//-----------------------------------------------------
// StepPhase
//-----------------------------------------------------

/// Represents the structural processing phases of
/// an individual simulation step.
///
/// These phases describe the engine lifecycle rather
/// than the execution order of gameplay systems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepPhase {
    SelectAttempts,
    ResolveActions,
    PrepareActions,
    PlanTransitions,
    CommitStep,
}

//-----------------------------------------------------
// StepPhase impl
//-----------------------------------------------------

impl StepPhase {
    /// Returns the initial phase of a simulation step.
    pub const FIRST: Self = Self::SelectAttempts;

    /// Returns the subsequent structural phase.
    ///
    /// Returns None after the final commitment phase.
    pub const fn next(self) -> Option<Self> {
        match self {
            Self::SelectAttempts => {
                Some(Self::ResolveActions)
            }

            Self::ResolveActions => {
                Some(Self::PrepareActions)
            }

            Self::PrepareActions => {
                Some(Self::PlanTransitions)
            }

            Self::PlanTransitions => {
                Some(Self::CommitStep)
            }

            Self::CommitStep => None,
        }
    }
}