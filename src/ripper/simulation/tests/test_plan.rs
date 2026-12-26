//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::{
    prepare_action,
    resolve_action,
    ActionAttempt,
    ActionAttemptIdAllocator,
    ActionBinding,
    ActionCode,
    ActionIntent,
    ActionRejection,
    ActionRequest,
    ActionVocabulary,
    PreparedAction,
};

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::{Offset, Position};

use crate::ripper::payload::{
    Payload,
    RuntimeValue,
};

use crate::ripper::world::change::{
    RelocationChange,
    WorldChange,
};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::{EntityId, LevelId};

use super::super::plan::{
    ActionPlan,
    ActionPlanDecision,
};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn prepare(
    actor: EntityId,
    intent: ActionIntent,
) -> PreparedAction {
    let registry = Registry::new(
        RegistryDefs::default(),
    );

    let code = ActionCode::new(7);

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(code, intent),
    ])
    .unwrap();

    let request = ActionRequest::new(actor, code);

    let resolved = resolve_action(
        &vocabulary,
        request,
    )
    .unwrap();

    prepare_action(&registry, resolved).unwrap()
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn action_plan_supports_empty_proposals() {
    let mut authority = NamespaceAuthority::new();

    let namespace = authority.allocate().unwrap().id();

    let actor = EntityId::new(namespace, 0);

    let action = prepare(actor, ActionIntent::Wait);

    let plan = ActionPlan::new(
        action,
        ActionPlanDecision::Proposed(vec![]),
    );

    assert_eq!(plan.action().actor(), actor);

    assert_eq!(
        plan.decision(),
        &ActionPlanDecision::Proposed(vec![]),
    );
}

#[test]
fn action_plan_supports_multiple_world_changes() {
    let mut authority = NamespaceAuthority::new();

    let entity_namespace =
        authority.allocate().unwrap().id();

    let level_namespace =
        authority.allocate().unwrap().id();

    let actor = EntityId::new(entity_namespace, 0);
    let other = EntityId::new(entity_namespace, 1);

    let level = LevelId::new(level_namespace, 0);

    let action = prepare(
        actor,
        ActionIntent::Move {
            offset: Offset::new(0, 1),
        },
    );

    let changes = vec![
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
    ];

    let plan = ActionPlan::new(
        action,
        ActionPlanDecision::Proposed(changes.clone()),
    );

    assert_eq!(
        plan.decision(),
        &ActionPlanDecision::Proposed(changes),
    );
}

#[test]
fn action_plan_preserves_rejection_information() {
    let mut authority = NamespaceAuthority::new();

    let namespace = authority.allocate().unwrap().id();

    let actor = EntityId::new(namespace, 0);

    let action = prepare(
        actor,
        ActionIntent::Move {
            offset: Offset::new(0, 1),
        },
    );

    let evidence = Payload::new([
        ("energy", RuntimeValue::Integer(0)),
    ])
    .unwrap();

    let rejection = ActionRejection::new(
        "test:energy_rule",
        "test:insufficient_energy",
        evidence,
    );

    let plan = ActionPlan::new(
        action,
        ActionPlanDecision::Rejected(rejection.clone()),
    );

    assert_eq!(plan.action().actor(), actor);

    assert_eq!(
        plan.decision(),
        &ActionPlanDecision::Rejected(rejection),
    );
}

#[test]
fn planning_preserves_action_attempt_identity() {
    let mut authority = NamespaceAuthority::new();

    let entity_namespace =
        authority.allocate().unwrap().id();

    let mut allocator = ActionAttemptIdAllocator::new(
        authority.allocate().unwrap(),
    );

    let actor = EntityId::new(entity_namespace, 0);

    let action = prepare(actor, ActionIntent::Wait);

    let attempt_id = allocator.allocate().unwrap();

    let attempt = ActionAttempt::new(attempt_id, action);

    let planned = attempt.map(|action| {
        ActionPlan::new(
            action,
            ActionPlanDecision::Proposed(vec![]),
        )
    });

    assert_eq!(planned.id(), attempt_id);

    let (id, plan) = planned.into_parts();

    let (action, decision) = plan.into_parts();

    assert_eq!(id, attempt_id);
    assert_eq!(action.actor(), actor);

    assert_eq!(
        decision,
        ActionPlanDecision::Proposed(vec![]),
    );
}