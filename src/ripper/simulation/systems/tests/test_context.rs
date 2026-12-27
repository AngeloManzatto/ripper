//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::actions::ActionVocabulary;

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::sprite::SpriteCell;

use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;
use crate::ripper::core::time::SimulationTick;

use crate::ripper::test_support::empty;

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::EntityId;
use crate::ripper::world::level::Level;
use crate::ripper::world::world::World;

use crate::ripper::world::change::{
    RelocationChange,
    WorldChange,
};

use super::super::SystemPlanningContext;

use super::super::super::Simulation;
use super::super::super::schedule::SystemKey;
use super::super::super::selection::StepSelection;
use super::super::super::resolution::resolve_selection;
use super::super::super::preparation::prepare_batch;

use super::super::super::plan::ActionPlanDecision;

use super::super::super::planning::{
    plan_batch,
    PlanningBatch,
};

use crate::ripper::world::spatial::index::build_solid_index;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn test_simulation() -> (
    Simulation,
    PlanningBatch<()>,
    EntityId,
    Location,
) {
    let registry = Arc::new(
        Registry::new(RegistryDefs {
            terrains: vec![empty()],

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
        "...",
        Arc::clone(&registry),
    )
    .unwrap();

    let mut world = World::new(registry);

    let level_id = world.add_level(level).unwrap();

    let origin = Location::new(
        level_id,
        Position::new(0, 0),
    );

    let actor = world
        .spawn_entity(def_id, origin)
        .unwrap();

    let simulation = Simulation::new(world);

    let batch = simulation.pending_batch().unwrap();

    let selection = StepSelection::new(
        &batch,
        [],
    )
    .unwrap();

    let vocabulary = ActionVocabulary::new([]).unwrap();

    let resolution = resolve_selection(
        simulation.world(),
        &selection,
        &vocabulary,
    );

    let preparation = prepare_batch(
        simulation.world().registry(),
        resolution,
    );

    let planning = plan_batch(
        preparation,
        |_| {
            Ok::<_, ()>(
                ActionPlanDecision::Proposed(vec![]),
            )
        },
    );

    (simulation, planning, actor, origin)
}

fn relocation(
    actor: EntityId,
    origin: Location,
) -> WorldChange {
    WorldChange::RelocateEntity(
        RelocationChange::new(
            actor,
            origin,
            Location::new(
                origin.level_id(),
                Position::new(0, 1),
            ),
        )
        .unwrap(),
    )
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn planning_context_exposes_simulation_information() {
    let (simulation, planning, _, _) = test_simulation();

    let key = SystemKey::new("test:system").unwrap();

    let context = SystemPlanningContext::new(
        &key,
        simulation.world(),
        &planning,
        &[],
    );

    assert_eq!(context.source(), &key);

    assert_eq!(
        context.target_tick(),
        SimulationTick::new(1),
    );

    assert!(std::ptr::eq(
        context.world(),
        simulation.world(),
    ));

    assert!(context.planning().results().is_empty());
    assert!(context.previous_proposals().is_empty());
    assert!(context.proposed_changes().is_empty());
}

#[test]
fn planning_context_attributes_proposed_changes() {
    let (simulation, planning, actor, origin) =
        test_simulation();

    let key = SystemKey::new("test:system").unwrap();

    let mut context = SystemPlanningContext::new(
        &key,
        simulation.world(),
        &planning,
        &[],
    );

    let change = relocation(actor, origin);

    context.propose_change(change.clone());

    let proposal = context.finish();

    assert_eq!(proposal.source(), &key);
    assert_eq!(proposal.changes(), &[change]);

    assert_eq!(
        simulation.world().get_component::<Location>(actor),
        Some(&origin),
    );
}

#[test]
fn planning_context_keeps_system_proposals_separate() {
    let (simulation, planning, actor, origin) =
        test_simulation();

    let first_key = SystemKey::new("test:first").unwrap();

    let second_key = SystemKey::new("test:second").unwrap();

    let mut first = SystemPlanningContext::new(
        &first_key,
        simulation.world(),
        &planning,
        &[],
    );

    first.propose_change(relocation(actor, origin));

    let previous = vec![first.finish()];

    let second = SystemPlanningContext::new(
        &second_key,
        simulation.world(),
        &planning,
        &previous,
    );

    assert_eq!(second.previous_proposals(), &previous);
    assert!(second.proposed_changes().is_empty());

    let proposal = second.finish();

    assert_eq!(proposal.source(), &second_key);
    assert!(proposal.changes().is_empty());

    assert_eq!(previous[0].changes().len(), 1);
}

#[test]
fn discarding_planning_context_does_not_modify_world() {
    let (simulation, planning, actor, origin) =
        test_simulation();

    let key = SystemKey::new("test:discarded").unwrap();

    let before_index = build_solid_index(
        simulation.world(),
    )
    .unwrap();

    {
        let mut context = SystemPlanningContext::new(
            &key,
            simulation.world(),
            &planning,
            &[],
        );

        context.propose_change(
            relocation(actor, origin),
        );

        assert_eq!(context.proposed_changes().len(), 1);

        // Context is dropped without collecting its
        // proposed changes.
    }

    assert_eq!(
        simulation.world().get_component::<Location>(actor),
        Some(&origin),
    );

    assert_eq!(
        simulation.world().solid_index(),
        &before_index,
    );

    assert_eq!(
        simulation.tick(),
        SimulationTick::ZERO,
    );

    assert!(simulation.event_log().is_empty());
}