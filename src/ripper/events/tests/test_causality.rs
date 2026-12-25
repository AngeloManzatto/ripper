//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeSet;

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::actions::ActionAttemptId;
use crate::ripper::events::{
    EventId,
    EventCause,
};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn event_cause_can_reference_action_attempt() {
    let mut authority = NamespaceAuthority::new();

    let namespace = authority.allocate().unwrap().id();

    let id = ActionAttemptId::new(namespace, 42);

    let cause = EventCause::ActionAttempt(id);

    let EventCause::ActionAttempt(recovered) = cause
    else {
        panic!("expected action attempt reference");
    };

    assert_eq!(recovered, id);
}

#[test]
fn event_cause_can_reference_another_event() {
    let mut authority = NamespaceAuthority::new();

    let namespace = authority.allocate().unwrap().id();

    let id = EventId::new(namespace, 42);

    let cause = EventCause::Event(id);

    let EventCause::Event(recovered) = cause
    else {
        panic!("expected event reference");
    };

    assert_eq!(recovered, id);
}

#[test]
fn multiple_distinct_causes_can_be_collected() {
    let mut authority = NamespaceAuthority::new();

    let action_namespace =
        authority.allocate().unwrap().id();

    let event_namespace =
        authority.allocate().unwrap().id();

    let action = EventCause::ActionAttempt(
        ActionAttemptId::new(action_namespace, 0),
    );

    let event = EventCause::Event(
        EventId::new(event_namespace, 0),
    );

    let mut causes = BTreeSet::new();

    assert!(causes.insert(action));
    assert!(causes.insert(event));

    // Duplicate causal references are not inserted.
    assert!(!causes.insert(event));

    assert_eq!(causes.len(), 2);
    assert!(causes.contains(&action));
    assert!(causes.contains(&event));
}