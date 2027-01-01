//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::actions::ActionRejection;

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::sprite::SpriteCell;

use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;
use crate::ripper::core::time::SimulationTick;

use crate::ripper::payload::Payload;
use crate::ripper::simulation::schedule::SystemKey;

use crate::ripper::test_support::{empty, wall};

use crate::ripper::world::change::{
    RelocationChange,
    WorldChange,
};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::{EntityId, LevelId};
use crate::ripper::world::level::Level;
use crate::ripper::world::world::World;

use super::super::{
    ChangeProposal,
    ProposalKey,
    ProposalRejection,
    RejectCompetingWrites,
    RejectNewOverlaps,
    resolve_conflict_policy,
};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn test_world(
    positions: &[usize],
) -> (World, LevelId, Vec<EntityId>) {
    let registry = Arc::new(
        Registry::new(RegistryDefs {
            terrains: vec![empty(), wall()],
            entities: vec![EntityDef::new(
                String::from("test:actor"),
                1,
                Grid::new(1, 1, SpriteCell::default()),
                Grid::new(1, 1, true),
            )],
            ..Default::default()
        }),
    );

    let def_id = registry
        .id_of::<EntityDef>("test:actor")
        .unwrap();

    let level = Level::from_layout(
        ".....",
        Arc::clone(&registry),
    )
    .unwrap();

    let mut world = World::new(registry);

    let level_id = world.add_level(level).unwrap();

    let actors = positions
        .iter()
        .map(|&col| {
            world.spawn_entity(
                def_id,
                Location::new(
                    level_id,
                    Position::new(0, col),
                ),
            )
            .unwrap()
        })
        .collect();

    (world, level_id, actors)
}

fn proposal(
    group: u32,
    entity: EntityId,
    level: LevelId,
    origin: usize,
    destination: usize,
) -> ChangeProposal {
    ChangeProposal::new(
        ProposalKey::System {
            system: SystemKey::new("test:system").unwrap(),
            group,
        },
        vec![WorldChange::RelocateEntity(
            RelocationChange::new(
                entity,
                Location::new(
                    level,
                    Position::new(0, origin),
                ),
                Location::new(
                    level,
                    Position::new(0, destination),
                ),
            )
            .unwrap(),
        )],
    )
}

fn rejection(code: &str) -> ActionRejection {
    ActionRejection::new(
        "test:policy",
        code,
        Payload::default(),
    )
}

#[test]
fn spatial_resolution_rejects_shared_destinations() {
    let (world, level, actors) = test_world(&[0, 2]);

    let first = proposal(0, actors[0], level, 0, 1);
    let second = proposal(1, actors[1], level, 2, 1);

    let reason = rejection("test:overlap");

    let policy = RejectNewOverlaps::new(
        reason.clone(),
    );

    let expected = vec![
        ProposalRejection::new(
            first.key().clone(),
            reason.clone(),
        ),
        ProposalRejection::new(
            second.key().clone(),
            reason,
        ),
    ];

    let result = resolve_conflict_policy(
        &world,
        SimulationTick::new(1),
        vec![second, first],
        &policy,
    )
    .unwrap();

    assert!(result.remaining().is_empty());
    assert_eq!(result.rejected(), expected.as_slice());
}

#[test]
fn spatial_resolution_permits_swapping_and_following() {
    let (world, level, actors) = test_world(&[0, 1]);

    let policy = RejectNewOverlaps::new(
        rejection("test:overlap"),
    );

    for second_destination in [0, 2] {
        let proposals = vec![
            proposal(0, actors[0], level, 0, 1),
            proposal(
                1,
                actors[1],
                level,
                1,
                second_destination,
            ),
        ];

        let result = resolve_conflict_policy(
            &world,
            SimulationTick::new(1),
            proposals.clone(),
            &policy,
        )
        .unwrap();

        assert!(result.rejected().is_empty());

        assert_eq!(
            result.remaining(),
            proposals.as_slice(),
        );
    }
}

#[test]
fn spatial_resolution_preserves_existing_overlaps() {
    let (world, level, actors) = test_world(&[0, 0, 0]);

    let candidate = proposal(
        0,
        actors[0],
        level,
        0,
        1,
    );

    let policy = RejectNewOverlaps::new(
        rejection("test:overlap"),
    );

    let result = resolve_conflict_policy(
        &world,
        SimulationTick::new(1),
        vec![candidate.clone()],
        &policy,
    )
    .unwrap();

    assert!(result.rejected().is_empty());
    assert_eq!(result.remaining(), &[candidate]);
}

#[test]
fn write_and_spatial_resolution_handle_cascading_rejections() {
    let (world, level, actors) = test_world(&[0, 1, 2]);

    let first = proposal(0, actors[0], level, 0, 1);
    let second = proposal(1, actors[1], level, 1, 2);

    let third = proposal(2, actors[2], level, 2, 3);
    let competing = proposal(3, actors[2], level, 2, 4);

    let write_reason = rejection("test:competing_write");
    let spatial_reason = rejection("test:overlap");

    let expected_writes = vec![
        ProposalRejection::new(
            third.key().clone(),
            write_reason.clone(),
        ),
        ProposalRejection::new(
            competing.key().clone(),
            write_reason.clone(),
        ),
    ];

    let expected_spatial = vec![
        ProposalRejection::new(
            first.key().clone(),
            spatial_reason.clone(),
        ),
        ProposalRejection::new(
            second.key().clone(),
            spatial_reason.clone(),
        ),
    ];

    let write_policy = RejectCompetingWrites::new(
        write_reason,
    );

    let spatial_policy = RejectNewOverlaps::new(
        spatial_reason,
    );

    let write_resolution = resolve_conflict_policy(
        &world,
        SimulationTick::new(1),
        vec![first, second, third, competing],
        &write_policy,
    )
    .unwrap();

    let (remaining, rejected_writes) =
        write_resolution.into_parts();

    assert_eq!(remaining.len(), 2);
    assert_eq!(rejected_writes, expected_writes);

    let spatial_resolution = resolve_conflict_policy(
        &world,
        SimulationTick::new(1),
        remaining,
        &spatial_policy,
    )
    .unwrap();

    assert!(spatial_resolution.remaining().is_empty());

    assert_eq!(
        spatial_resolution.rejected(),
        expected_spatial.as_slice(),
    );

    for (col, &actor) in actors.iter().enumerate() {
        assert_eq!(
            world.get_component::<Location>(actor),
            Some(&Location::new(
                level,
                Position::new(0, col),
            )),
        );
    }
}

