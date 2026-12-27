//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::{
    ActionAttemptId,
    ActionAttemptIdAllocator,
};

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::Position;

use crate::ripper::simulation::schedule::SystemKey;

use crate::ripper::world::change::{
    RelocationChange,
    WorldChange,
};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::{EntityId, LevelId};

use super::super::{
    ChangeProposal,
    ProposalKey,
};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn test_attempt() -> ActionAttemptId {
    let mut authority = NamespaceAuthority::new();

    let mut allocator = ActionAttemptIdAllocator::new(
        authority.allocate().unwrap(),
    );

    allocator.allocate().unwrap()
}

fn test_changes() -> Vec<WorldChange> {
    let mut authority = NamespaceAuthority::new();

    let entity_namespace =
        authority.allocate().unwrap().id();

    let level_namespace =
        authority.allocate().unwrap().id();

    let actor = EntityId::new(entity_namespace, 0);
    let other = EntityId::new(entity_namespace, 1);

    let level = LevelId::new(level_namespace, 0);

    vec![
        WorldChange::RelocateEntity(
            RelocationChange::new(
                other,
                Location::new(level, Position::new(0, 1)),
                Location::new(level, Position::new(0, 2)),
            )
            .unwrap(),
        ),

        WorldChange::RelocateEntity(
            RelocationChange::new(
                actor,
                Location::new(level, Position::new(0, 0)),
                Location::new(level, Position::new(0, 1)),
            )
            .unwrap(),
        ),
    ]
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn change_proposal_preserves_action_identity_and_group() {
    let key = ProposalKey::ActionAttempt(test_attempt());

    let changes = test_changes();

    let proposal = ChangeProposal::new(
        key.clone(),
        changes.clone(),
    );

    assert_eq!(proposal.key(), &key);
    assert_eq!(proposal.changes(), changes.as_slice());
    assert_eq!(proposal.changes().len(), 2);
}

#[test]
fn change_proposal_supports_empty_change_groups() {
    let key = ProposalKey::ActionAttempt(test_attempt());

    let proposal = ChangeProposal::new(
        key.clone(),
        vec![],
    );

    assert_eq!(proposal.key(), &key);
    assert!(proposal.changes().is_empty());
}

#[test]
fn system_proposal_keys_support_independent_groups() {
    let system = SystemKey::new("test:environment").unwrap();

    let first = ProposalKey::System {
        system: system.clone(),
        group: 0,
    };

    let second = ProposalKey::System {
        system,
        group: 1,
    };

    let other = ProposalKey::System {
        system: SystemKey::new("test:other").unwrap(),
        group: 0,
    };

    assert_ne!(first, second);
    assert_ne!(first, other);
    assert_ne!(second, other);
}

#[test]
fn consuming_change_proposal_preserves_parts() {
    let key = ProposalKey::ActionAttempt(test_attempt());

    let changes = test_changes();

    let proposal = ChangeProposal::new(
        key.clone(),
        changes.clone(),
    );

    let (recovered_key, recovered_changes) =
        proposal.into_parts();

    assert_eq!(recovered_key, key);
    assert_eq!(recovered_changes, changes);
}