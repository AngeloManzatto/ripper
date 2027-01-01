//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::convert::Infallible;
use std::sync::Arc;

use crate::ripper::actions::ActionRejection;

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::core::time::SimulationTick;
use crate::ripper::payload::Payload;

use crate::ripper::simulation::schedule::SystemKey;

use crate::ripper::world::world::World;

use super::super::{
    ChangeProposal,
    ConflictPolicy,
    ProposalKey,
    ProposalRejection,
};

use std::cell::Cell;

use super::super::{
    ConflictEvaluationError,
    evaluate_conflict_policy,
};

use super::super::resolve_conflict_policy;

//-----------------------------------------------------
// FixedConflictPolicy
//-----------------------------------------------------

struct FixedConflictPolicy {
    result: Result<Vec<ProposalRejection>, &'static str>,
    calls: Cell<usize>,
}

impl FixedConflictPolicy {
    fn new(
        result: Result<Vec<ProposalRejection>, &'static str>,
    ) -> Self {
        Self {
            result,
            calls: Cell::new(0),
        }
    }
}

impl ConflictPolicy for FixedConflictPolicy {
    type Error = &'static str;

    fn evaluate(
        &self,
        _world: &World,
        _target_tick: SimulationTick,
        _proposals: &[ChangeProposal],
    ) -> Result<Vec<ProposalRejection>, Self::Error> {
        self.calls.set(self.calls.get() + 1);

        self.result.clone()
    }
}

//-----------------------------------------------------
// Evaluation helpers
//-----------------------------------------------------

fn evaluation_world() -> World {
    World::new(Arc::new(
        Registry::new(RegistryDefs::default()),
    ))
}

fn evaluation_proposal(group: u32) -> ChangeProposal {
    ChangeProposal::new(
        ProposalKey::System {
            system: SystemKey::new("test:system").unwrap(),
            group,
        },
        vec![],
    )
}

fn evaluation_rejection(
    key: &ProposalKey,
) -> ProposalRejection {
    ProposalRejection::new(
        key.clone(),
        ActionRejection::new(
            "test:policy",
            "test:rejected",
            Payload::default(),
        ),
    )
}

#[test]
fn proposal_rejection_preserves_rule_information() {
    let key = ProposalKey::System {
        system: SystemKey::new("test:system").unwrap(),
        group: 0,
    };

    let rejection = ActionRejection::new(
        "test:rule",
        "test:reason",
        Payload::default(),
    );

    let result = ProposalRejection::new(
        key.clone(),
        rejection.clone(),
    );

    assert_eq!(result.key(), &key);
    assert_eq!(result.rejection(), &rejection);

    assert_eq!(
        result.into_parts(),
        (key, rejection),
    );
}

//-----------------------------------------------------
// TestConflictPolicy
//-----------------------------------------------------

struct TestConflictPolicy {
    rejected_key: ProposalKey,
}

impl ConflictPolicy for TestConflictPolicy {
    type Error = Infallible;

    fn evaluate(
        &self,
        _world: &World,
        _target_tick: SimulationTick,
        proposals: &[ChangeProposal],
    ) -> Result<Vec<ProposalRejection>, Self::Error> {
        let rejections = proposals
            .iter()
            .filter(|proposal| {
                proposal.key() == &self.rejected_key
            })
            .map(|proposal| {
                ProposalRejection::new(
                    proposal.key().clone(),
                    ActionRejection::new(
                        "test:policy",
                        "test:rejected",
                        Payload::default(),
                    ),
                )
            })
            .collect();

        Ok(rejections)
    }
}

#[test]
fn conflict_policy_can_reject_specific_proposal_groups() {
    let world = World::new(Arc::new(
        Registry::new(RegistryDefs::default()),
    ));

    let system = SystemKey::new("test:system").unwrap();

    let first_key = ProposalKey::System {
        system: system.clone(),
        group: 0,
    };

    let second_key = ProposalKey::System {
        system,
        group: 1,
    };

    let proposals = [
        ChangeProposal::new(first_key, vec![]),
        ChangeProposal::new(second_key.clone(), vec![]),
    ];

    let policy = TestConflictPolicy {
        rejected_key: second_key.clone(),
    };

    let rejections = policy
        .evaluate(
            &world,
            SimulationTick::new(1),
            &proposals,
        )
        .unwrap();

    assert_eq!(rejections.len(), 1);
    assert_eq!(rejections[0].key(), &second_key);

    assert_eq!(
        rejections[0].rejection().reason_code(),
        "test:rejected",
    );
}

#[test]
fn conflict_evaluation_orders_valid_rejections() {
    let world = evaluation_world();

    let proposals = [
        evaluation_proposal(1),
        evaluation_proposal(0),
    ];

    let first = evaluation_rejection(proposals[1].key());
    let second = evaluation_rejection(proposals[0].key());

    let policy = FixedConflictPolicy::new(
        Ok(vec![second.clone(), first.clone()]),
    );

    let result = evaluate_conflict_policy(
        &world,
        SimulationTick::new(1),
        &proposals,
        &policy,
    )
    .unwrap();

    assert_eq!(result, vec![first, second]);
    assert_eq!(policy.calls.get(), 1);
}

#[test]
fn conflict_evaluation_rejects_duplicate_proposal_keys() {
    let world = evaluation_world();

    let proposals = [
        evaluation_proposal(0),
        evaluation_proposal(0),
    ];

    let policy = FixedConflictPolicy::new(Ok(vec![]));

    let result = evaluate_conflict_policy(
        &world,
        SimulationTick::new(1),
        &proposals,
        &policy,
    );

    assert_eq!(
        result,
        Err(
            ConflictEvaluationError::DuplicateProposalKey(
                proposals[0].key().clone(),
            ),
        ),
    );

    assert_eq!(policy.calls.get(), 0);
}

#[test]
fn conflict_evaluation_detects_unknown_rejected_proposal() {
    let world = evaluation_world();

    let proposals = [evaluation_proposal(0)];

    let unknown = evaluation_proposal(99);

    let policy = FixedConflictPolicy::new(
        Ok(vec![
            evaluation_rejection(unknown.key()),
        ]),
    );

    let result = evaluate_conflict_policy(
        &world,
        SimulationTick::new(1),
        &proposals,
        &policy,
    );

    assert_eq!(
        result,
        Err(
            ConflictEvaluationError::UnknownRejectedProposal(
                unknown.key().clone(),
            ),
        ),
    );
}

#[test]
fn conflict_evaluation_detects_duplicate_rejections() {
    let world = evaluation_world();

    let proposals = [evaluation_proposal(0)];

    let rejection =
        evaluation_rejection(proposals[0].key());

    let policy = FixedConflictPolicy::new(
        Ok(vec![rejection.clone(), rejection]),
    );

    let result = evaluate_conflict_policy(
        &world,
        SimulationTick::new(1),
        &proposals,
        &policy,
    );

    assert_eq!(
        result,
        Err(
            ConflictEvaluationError::DuplicateRejection(
                proposals[0].key().clone(),
            ),
        ),
    );
}

#[test]
fn conflict_evaluation_preserves_policy_errors() {
    let world = evaluation_world();

    let proposals = [evaluation_proposal(0)];

    let policy = FixedConflictPolicy::new(
        Err("evaluation failed"),
    );

    let result = evaluate_conflict_policy(
        &world,
        SimulationTick::new(1),
        &proposals,
        &policy,
    );

    assert_eq!(
        result,
        Err(
            ConflictEvaluationError::Policy(
                "evaluation failed",
            ),
        ),
    );
}

//-----------------------------------------------------
// CascadingPolicy
//-----------------------------------------------------

struct CascadingPolicy {
    calls: Cell<usize>,
}

impl ConflictPolicy for CascadingPolicy {
    type Error = Infallible;

    fn evaluate(
        &self,
        _world: &World,
        _target_tick: SimulationTick,
        proposals: &[ChangeProposal],
    ) -> Result<Vec<ProposalRejection>, Self::Error> {
        self.calls.set(self.calls.get() + 1);

        for group in [1, 0] {
            let candidate = evaluation_proposal(group);

            if proposals.iter().any(|proposal| {
                proposal.key() == candidate.key()
            }) {
                return Ok(vec![
                    evaluation_rejection(candidate.key()),
                ]);
            }
        }

        Ok(vec![])
    }
}

#[test]
fn conflict_resolution_continues_until_stable() {
    let world = evaluation_world();

    let first = evaluation_proposal(0);
    let second = evaluation_proposal(1);
    let third = evaluation_proposal(2);

    let expected = vec![
        evaluation_rejection(first.key()),
        evaluation_rejection(second.key()),
    ];

    let policy = CascadingPolicy {
        calls: Cell::new(0),
    };

    let resolution = resolve_conflict_policy(
        &world,
        SimulationTick::new(1),
        vec![third.clone(), first, second],
        &policy,
    )
    .unwrap();

    assert_eq!(
        resolution.remaining(),
        &[third],
    );

    assert_eq!(
        resolution.rejected(),
        expected.as_slice(),
    );

    assert_eq!(policy.calls.get(), 3);
}