//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::ActionAttemptId;

use super::EventId;

//-----------------------------------------------------
// EventCause
//-----------------------------------------------------

/// References a recorded occurrence that contributed
/// to producing a domain event.
///
/// A causal reference identifies its source without
/// duplicating the source's underlying information.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
)]
pub enum EventCause {
    ActionAttempt(ActionAttemptId),
    Event(EventId),
}