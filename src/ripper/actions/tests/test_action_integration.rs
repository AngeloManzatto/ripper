//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::{
    ActionBinding,
    ActionCode,
    ActionIntent,
    ActionRequest,
    ActionRequestBuffer,
    ActionVocabulary,
    ActionResolutionError,
    resolve_action,
};

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::Offset;

use crate::ripper::world::ids::EntityId;

use std::sync::Arc;

use crate::ripper::content::{Registry, RegistryDefs};
use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::sprite::SpriteCell;

use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;

use crate::ripper::test_support::{empty, wall};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::level::Level;
use crate::ripper::world::world::World;

use crate::ripper::world::spatial::index::
    build_solid_index;

use crate::ripper::world::spatial::movement::
    assess_relative_movement;

//-----------------------------------------------------
// Test helper
//-----------------------------------------------------

fn test_actor() -> EntityId {
    let mut authority = NamespaceAuthority::new();

    let namespace = authority
        .allocate()
        .unwrap()
        .id();

    EntityId::new(namespace, 0)
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn collected_requests_resolve_independently() {
    let actor_a = test_actor();
    let actor_b = test_actor();

    let movement = ActionIntent::Move {
        offset: Offset::new(0, 1),
    };

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(4),
            movement,
        ),
        ActionBinding::new(
            ActionCode::new(0),
            ActionIntent::Wait,
        ),
    ])
    .unwrap();

    let first = ActionRequest::new(
        actor_a,
        ActionCode::new(4),
    );

    let second = ActionRequest::new(
        actor_b,
        ActionCode::new(0),
    );

    let mut buffer = ActionRequestBuffer::new();

    buffer.push(first);
    buffer.push(second);
    buffer.push(first);

    let resolved: Vec<_> = buffer
        .take_all()
        .into_iter()
        .map(|request| {
            resolve_action(&vocabulary, request).unwrap()
        })
        .collect();

    assert_eq!(resolved.len(), 3);
    assert!(buffer.is_empty());

    assert_eq!(resolved[0].request(), first);
    assert_eq!(resolved[0].intent(), movement);

    assert_eq!(resolved[1].request(), second);
    assert_eq!(resolved[1].intent(), ActionIntent::Wait);

    assert_eq!(resolved[2].request(), first);
    assert_eq!(resolved[2].intent(), movement);
}

#[test]
fn batch_resolution_preserves_individual_errors() {
    let actor = test_actor();

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(7),
            ActionIntent::Wait,
        ),
    ])
    .unwrap();

    let valid = ActionRequest::new(
        actor,
        ActionCode::new(7),
    );

    let invalid = ActionRequest::new(
        actor,
        ActionCode::new(99),
    );

    let mut buffer = ActionRequestBuffer::new();

    buffer.push(valid);
    buffer.push(invalid);
    buffer.push(valid);

    let results: Vec<_> = buffer
        .take_all()
        .into_iter()
        .map(|request| {
            resolve_action(&vocabulary, request)
        })
        .collect();

    assert_eq!(results.len(), 3);

    assert_eq!(
        results[0].as_ref().unwrap().request(),
        valid
    );

    assert_eq!(
        results[1],
        Err(
            ActionResolutionError::UnboundCode {
                request: invalid,
            }
        )
    );

    assert_eq!(
        results[2].as_ref().unwrap().request(),
        valid
    );
}

#[test]
fn actors_can_use_independent_action_vocabularies() {
    let actor_a = test_actor();
    let actor_b = test_actor();

    let code = ActionCode::new(1);

    let movement = ActionIntent::Move {
        offset: Offset::new(-1, 0),
    };

    let vocabulary_a = ActionVocabulary::new([
        ActionBinding::new(
            code,
            ActionIntent::Wait,
        ),
    ])
    .unwrap();

    let vocabulary_b = ActionVocabulary::new([
        ActionBinding::new(code, movement),
    ])
    .unwrap();

    let mut buffer = ActionRequestBuffer::new();

    buffer.push(ActionRequest::new(actor_a, code));
    buffer.push(ActionRequest::new(actor_b, code));

    let batch = buffer.take_all();

    let first = resolve_action(
        &vocabulary_a,
        batch[0],
    )
    .unwrap();

    let second = resolve_action(
        &vocabulary_b,
        batch[1],
    )
    .unwrap();

    assert_eq!(first.request().actor(), actor_a);
    assert_eq!(second.request().actor(), actor_b);

    assert_eq!(first.request().code(), code);
    assert_eq!(second.request().code(), code);

    assert_eq!(first.intent(), ActionIntent::Wait);
    assert_eq!(second.intent(), movement);
}

#[test]
fn resolved_movement_supports_spatial_assessment() {
    let registry = Arc::new(Registry::new(RegistryDefs {
        terrains: vec![empty(), wall()],
        entities: vec![
            EntityDef::new(
                String::from("test:actor"),
                1,
                Grid::new(1, 1, SpriteCell::default()),
                Grid::new(1, 1, true),
            ),
        ],
        ..Default::default()
    }));

    let def_id = registry
        .id_of::<EntityDef>("test:actor")
        .unwrap();

    let level = Level::from_layout(
        "..#.",
        Arc::clone(&registry),
    )
    .unwrap();

    let mut world = World::new(registry);

    let level_id = world.add_level(level).unwrap();

    let origin = Location::new(
        level_id,
        Position::new(0, 1),
    );

    let actor = world
        .spawn_entity(def_id, origin)
        .unwrap();

    let before_index =
        build_solid_index(&world).unwrap();

    let vocabulary = ActionVocabulary::new([
        ActionBinding::new(
            ActionCode::new(7),
            ActionIntent::Move {
                offset: Offset::new(0, 1),
            },
        ),
    ])
    .unwrap();

    let request = ActionRequest::new(
        actor,
        ActionCode::new(7),
    );

    let resolved = resolve_action(
        &vocabulary,
        request,
    )
    .unwrap();

    let assessment = match resolved.intent() {
        ActionIntent::Move { offset } => {
            assess_relative_movement(
                &world,
                resolved.request().actor(),
                offset,
            )
            .unwrap()
        }

        ActionIntent::Wait => {
            panic!("expected movement intention")
        }
    };

    assert_eq!(
        assessment.destination.location,
        Location::new(level_id, Position::new(0, 2))
    );

    assert_eq!(
        assessment.destination.terrain_obstructions.len(),
        1
    );

    assert_eq!(
        assessment.destination.terrain_obstructions[0].position,
        Position::new(0, 2)
    );

    // Neither translation nor assessment modifies World.
    assert_eq!(
        world.get_component::<Location>(actor),
        Some(&origin)
    );

    assert_eq!(world.entity_count(), 1);
    assert_eq!(world.solid_index(), &before_index);
}