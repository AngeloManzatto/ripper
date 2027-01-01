//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::Position;

use crate::ripper::simulation::schedule::SystemKey;

use crate::ripper::world::change::{
    RelocationChange,
    WorldChange,
    WorldChangeTarget,
};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::{EntityId, LevelId};

use super::super::{
    ChangeProposal,
    ProposalKey,
    WriteClaim,
    CompetingWrite,
    competing_writes,
};

use std::sync::Arc;

use crate::ripper::actions::ActionRejection;

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::core::time::SimulationTick;
use crate::ripper::payload::Payload;
use crate::ripper::world::world::World;

use super::super::{
    RejectCompetingWrites,
    ProposalRejection,
    evaluate_conflict_policy,
};

use super::super::resolve_conflict_policy;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn test_ids() -> (EntityId, EntityId, LevelId) {
    let mut authority = NamespaceAuthority::new();

    let entities = authority.allocate().unwrap().id();
    let levels = authority.allocate().unwrap().id();

    (
        EntityId::new(entities, 0),
        EntityId::new(entities, 1),
        LevelId::new(levels, 0),
    )
}

fn relocation(
    entity: EntityId,
    level: LevelId,
    origin_col: usize,
    destination_col: usize,
) -> WorldChange {
    WorldChange::RelocateEntity(
        RelocationChange::new(
            entity,
            Location::new(
                level,
                Position::new(0, origin_col),
            ),
            Location::new(
                level,
                Position::new(0, destination_col),
            ),
        )
        .unwrap(),
    )
}

fn proposal(
    group: u32,
    changes: Vec<WorldChange>,
) -> ChangeProposal {
    ChangeProposal::new(
        ProposalKey::System {
            system: SystemKey::new("test:system").unwrap(),
            group,
        },
        changes,
    )
}

fn policy_world() -> World {
    World::new(Arc::new(
        Registry::new(RegistryDefs::default()),
    ))
}

fn policy_rejection() -> ActionRejection {
    ActionRejection::new(
        "test:neutral_write_policy",
        "test:competing_write",
        Payload::default(),
    )
}

#[test]
fn distinct_entities_have_independent_write_targets() {
    let (first, second, level) = test_ids();

    let proposals = [
        proposal(
            0,
            vec![relocation(first, level, 0, 2)],
        ),
        proposal(
            1,
            vec![relocation(second, level, 1, 2)],
        ),
    ];

    assert!(competing_writes(&proposals).is_empty());
}

#[test]
fn competing_relocations_preserve_proposal_provenance() {
    let (entity, _, level) = test_ids();

    let first = proposal(
        0,
        vec![relocation(entity, level, 0, 1)],
    );

    let second = proposal(
        1,
        vec![relocation(entity, level, 0, 2)],
    );

    let expected = vec![CompetingWrite {
        target: WorldChangeTarget::EntityLocation(entity),
        claims: vec![
            WriteClaim {
                proposal: first.key().clone(),
                change_index: 0,
            },
            WriteClaim {
                proposal: second.key().clone(),
                change_index: 0,
            },
        ],
    }];

    assert_eq!(
        competing_writes(&[
            first.clone(),
            second.clone(),
        ]),
        expected,
    );

    assert_eq!(
        competing_writes(&[second, first]),
        expected,
    );
}

#[test]
fn repeated_targets_within_proposal_are_detected() {
    let (entity, _, level) = test_ids();

    let candidate = proposal(
        0,
        vec![
            relocation(entity, level, 0, 1),
            relocation(entity, level, 0, 2),
        ],
    );

    let key = candidate.key().clone();

    assert_eq!(
        competing_writes(&[candidate]),
        vec![CompetingWrite {
            target: WorldChangeTarget::EntityLocation(entity),
            claims: vec![
                WriteClaim {
                    proposal: key.clone(),
                    change_index: 0,
                },
                WriteClaim {
                    proposal: key,
                    change_index: 1,
                },
            ],
        }],
    );
}

#[test]
fn neutral_write_policy_preserves_independent_proposals() {
    let world = policy_world();

    let (first, second, level) = test_ids();

    let proposals = [
        proposal(
            0,
            vec![relocation(first, level, 0, 2)],
        ),
        proposal(
            1,
            vec![relocation(second, level, 1, 2)],
        ),
    ];

    let policy = RejectCompetingWrites::new(
        policy_rejection(),
    );

    let rejections = evaluate_conflict_policy(
        &world,
        SimulationTick::new(1),
        &proposals,
        &policy,
    )
    .unwrap();

    assert!(rejections.is_empty());
}

#[test]
fn neutral_write_policy_rejects_all_competing_proposals() {
    let world = policy_world();

    let (entity, other, level) = test_ids();

    let first = proposal(
        0,
        vec![relocation(entity, level, 0, 1)],
    );

    let second = proposal(
        1,
        vec![relocation(entity, level, 0, 2)],
    );

    let independent = proposal(
        2,
        vec![relocation(other, level, 0, 3)],
    );

    let rejection = policy_rejection();

    let policy = RejectCompetingWrites::new(
        rejection.clone(),
    );

    let expected = vec![
        ProposalRejection::new(
            first.key().clone(),
            rejection.clone(),
        ),
        ProposalRejection::new(
            second.key().clone(),
            rejection,
        ),
    ];

    let forward = evaluate_conflict_policy(
        &world,
        SimulationTick::new(1),
        &[
            first.clone(),
            second.clone(),
            independent.clone(),
        ],
        &policy,
    )
    .unwrap();

    let reverse = evaluate_conflict_policy(
        &world,
        SimulationTick::new(1),
        &[independent, second, first],
        &policy,
    )
    .unwrap();

    assert_eq!(forward, expected);
    assert_eq!(reverse, expected);
}

#[test]
fn neutral_write_policy_rejects_each_proposal_once() {
    let world = policy_world();

    let (first, second, level) = test_ids();

    let combined = proposal(
        0,
        vec![
            relocation(first, level, 0, 1),
            relocation(second, level, 0, 1),
        ],
    );

    let competing_first = proposal(
        1,
        vec![relocation(first, level, 0, 2)],
    );

    let competing_second = proposal(
        2,
        vec![relocation(second, level, 0, 2)],
    );

    let rejection = policy_rejection();

    let policy = RejectCompetingWrites::new(
        rejection.clone(),
    );

    let expected = vec![
        ProposalRejection::new(
            combined.key().clone(),
            rejection.clone(),
        ),
        ProposalRejection::new(
            competing_first.key().clone(),
            rejection.clone(),
        ),
        ProposalRejection::new(
            competing_second.key().clone(),
            rejection,
        ),
    ];

    let rejections = evaluate_conflict_policy(
        &world,
        SimulationTick::new(1),
        &[
            combined,
            competing_first,
            competing_second,
        ],
        &policy,
    )
    .unwrap();

    assert_eq!(rejections, expected);
}

#[test]
fn neutral_write_policy_rejects_internal_competing_writes() {
    let world = policy_world();

    let (entity, _, level) = test_ids();

    let candidate = proposal(
        0,
        vec![
            relocation(entity, level, 0, 1),
            relocation(entity, level, 0, 2),
        ],
    );

    let rejection = policy_rejection();

    let policy = RejectCompetingWrites::new(
        rejection.clone(),
    );

    let expected = ProposalRejection::new(
        candidate.key().clone(),
        rejection,
    );

    let rejections = evaluate_conflict_policy(
        &world,
        SimulationTick::new(1),
        &[candidate],
        &policy,
    )
    .unwrap();

    assert_eq!(rejections, vec![expected]);
}

#[test]
fn write_resolution_removes_entire_rejected_proposals() {
    let world = policy_world();

    let (entity, companion, level) = test_ids();

    let unrelated = EntityId::new(
        entity.namespace(),
        2,
    );

    let first = proposal(
        0,
        vec![
            relocation(entity, level, 0, 1),
            relocation(companion, level, 1, 2),
        ],
    );

    let second = proposal(
        1,
        vec![
            relocation(entity, level, 0, 2),
        ],
    );

    let independent = proposal(
        2,
        vec![
            relocation(unrelated, level, 0, 3),
        ],
    );

    let rejection = policy_rejection();

    let policy = RejectCompetingWrites::new(
        rejection.clone(),
    );

    let expected = vec![
        ProposalRejection::new(
            first.key().clone(),
            rejection.clone(),
        ),
        ProposalRejection::new(
            second.key().clone(),
            rejection,
        ),
    ];

    let resolution = resolve_conflict_policy(
        &world,
        SimulationTick::new(1),
        vec![
            independent.clone(),
            second,
            first,
        ],
        &policy,
    )
    .unwrap();

    assert_eq!(
        resolution.remaining(),
        &[independent],
    );

    assert_eq!(
        resolution.rejected(),
        expected.as_slice(),
    );
}