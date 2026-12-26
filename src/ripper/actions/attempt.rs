//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::ActionAttemptId;

//-----------------------------------------------------
// ActionAttempt
//-----------------------------------------------------

/// Associates an action processing stage with the
/// identity of its original action attempt.
///
/// The identity remains unchanged as the attempt
/// progresses through different processing stages.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ActionAttempt<T> {
    id: ActionAttemptId,
    stage: T,
}

//-----------------------------------------------------
// ActionAttempt impl
//-----------------------------------------------------

impl<T> ActionAttempt<T> {
    /// Associates an attempt identity with a stage.
    pub fn new(id: ActionAttemptId, stage: T) -> Self {
        Self { id, stage }
    }

    /// Returns the identity of the action attempt.
    pub const fn id(&self) -> ActionAttemptId {
        self.id
    }

    /// Returns the current processing stage.
    pub fn stage(&self) -> &T {
        &self.stage
    }

    /// Consumes the attempt and returns its owned parts.
    pub fn into_parts(self) -> (ActionAttemptId, T) {
        (self.id, self.stage)
    }

    /// Transforms the processing stage while preserving
    /// the identity of the action attempt.
    pub fn map<U>(
        self,
        transform: impl FnOnce(T) -> U,
    ) -> ActionAttempt<U> {
        ActionAttempt::new(
            self.id,
            transform(self.stage),
        )
    }

    /// Performs a fallible stage transformation.
    ///
    /// Both success and failure preserve the identity
    /// of the original action attempt.
    pub fn try_map<U, E>(
        self,
        transform: impl FnOnce(T) -> Result<U, E>,
    ) -> Result<ActionAttempt<U>, ActionAttempt<E>> {
        let (id, stage) = self.into_parts();

        match transform(stage) {
            Ok(value) => Ok(ActionAttempt::new(id, value)),
            Err(error) => Err(ActionAttempt::new(id, error)),
        }
    }
}