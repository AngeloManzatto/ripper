//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::content::{
    Registry,
    RegistryDefs,
};

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::sprite::SpriteCell;

use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;

use crate::ripper::test_support::{empty, wall};

use crate::ripper::world::change::RelocationChange;
use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::{EntityId, LevelId};
use crate::ripper::world::level::Level;

use crate::ripper::world::world::{
    PlacementError,
    World,
};

use super::super::index::build_solid_index;

use super::super::projection::{
    project_relocation,
    RelocationProjectionError,
};

use super::super::occupancy::{
    ProjectedCellOverlap,
    ProjectedCellOverlapAssessment,
    ProjectedOccupancy,
    ProjectedOccupancyError,
    ProjectedCellDependency,
};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn test_world(
    collision: Grid<bool>,
) -> (World, EntityId, Location, LevelId) {
    let sprite = Grid::new(
        collision.width(),
        collision.height(),
        SpriteCell::default(),
    );

    let registry = Arc::new(
        Registry::new(RegistryDefs {
            terrains: vec![empty(), wall()],

            entities: vec![EntityDef::new(
                String::from("test:actor"),
                1,
                sprite,
                collision,
            )],

            ..Default::default()
        }),
    );

    let def_id = registry
        .id_of::<EntityDef>("test:actor")
        .unwrap();

    let first = Level::from_layout(
        "..#.",
        Arc::clone(&registry),
    )
    .unwrap();

    let second = Level::from_layout(
        "....",
        Arc::clone(&registry),
    )
    .unwrap();

    let mut world = World::new(registry);

    let first_id = world.add_level(first).unwrap();
    let second_id = world.add_level(second).unwrap();

    let origin = Location::new(
        first_id,
        Position::new(0, 0),
    );

    let actor = world
        .spawn_entity(def_id, origin)
        .unwrap();

    (world, actor, origin, second_id)
}

//-----------------------------------------------------
// Multiple entity helper
//-----------------------------------------------------

fn test_two_actors() -> (
    World,
    EntityId,
    EntityId,
    Location,
    Location,
) {
    let (mut world, first, first_origin, _) = test_world(
        Grid::new(1, 1, true),
    );

    let def_id = world
        .get_entity(first)
        .unwrap()
        .def_id();

    let second_origin = Location::new(
        first_origin.level_id(),
        Position::new(0, 1),
    );

    let second = world
        .spawn_entity(def_id, second_origin)
        .unwrap();

    (
        world,
        first,
        second,
        first_origin,
        second_origin,
    )
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn relocation_projection_resolves_multiple_solid_cells() {
    let (world, actor, origin, _) = test_world(
        Grid::new(2, 1, true),
    );

    let before_index = build_solid_index(&world).unwrap();

    let destination = Location::new(
        origin.level_id(),
        Position::new(0, 1),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let projection = project_relocation(
        &world,
        change,
    )
    .unwrap();

    assert_eq!(projection.change(), &change);

    assert_eq!(
        projection.origin_cells(),
        &[
            Position::new(0, 0),
            Position::new(0, 1),
        ],
    );

    assert_eq!(
        projection.destination_cells(),
        &[
            Position::new(0, 1),
            Position::new(0, 2),
        ],
    );

    assert_eq!(
        world.get_component::<Location>(actor),
        Some(&origin),
    );

    assert_eq!(world.solid_index(), &before_index);
}

#[test]
fn relocation_projection_borrows_indexed_footprint() {
    let (world, actor, origin, _) = test_world(
        Grid::new(2, 1, true),
    );

    let destination = Location::new(
        origin.level_id(),
        Position::new(0, 1),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let projection = project_relocation(
        &world,
        change,
    )
    .unwrap();

    let (_, indexed_cells) = world
        .solid_index()
        .footprint_of(actor)
        .unwrap();

    assert!(std::ptr::eq(
        projection.origin_cells(),
        indexed_cells,
    ));
}

#[test]
fn relocation_projection_supports_level_transitions() {
    let (world, actor, origin, second_level) = test_world(
        Grid::new(1, 1, true),
    );

    let destination = Location::new(
        second_level,
        origin.position(),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let projection = project_relocation(
        &world,
        change,
    )
    .unwrap();

    assert_eq!(
        projection.origin_cells(),
        projection.destination_cells(),
    );

    assert_ne!(
        projection.change().origin().level_id(),
        projection.change().destination().level_id(),
    );
}

#[test]
fn relocation_projection_supports_empty_solid_footprints() {
    let (world, actor, origin, _) = test_world(
        Grid::new(1, 1, false),
    );

    let destination = Location::new(
        origin.level_id(),
        Position::new(0, 1),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let projection = project_relocation(
        &world,
        change,
    )
    .unwrap();

    assert!(projection.origin_cells().is_empty());
    assert!(projection.destination_cells().is_empty());
}

#[test]
fn relocation_projection_detects_stale_origin() {
    let (world, actor, actual, _) = test_world(
        Grid::new(1, 1, true),
    );

    let stale = Location::new(
        actual.level_id(),
        Position::new(0, 1),
    );

    let destination = Location::new(
        actual.level_id(),
        Position::new(0, 2),
    );

    let change = RelocationChange::new(
        actor,
        stale,
        destination,
    )
    .unwrap();

    let result = project_relocation(
        &world,
        change,
    );

    assert_eq!(
        result,
        Err(RelocationProjectionError::StaleOrigin {
            entity_id: actor,
            expected: stale,
            actual,
        }),
    );
}

#[test]
fn relocation_projection_detects_invalid_destination() {
    let (world, actor, origin, _) = test_world(
        Grid::new(2, 1, true),
    );

    let destination = Location::new(
        origin.level_id(),
        Position::new(0, 3),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let result = project_relocation(
        &world,
        change,
    );

    assert_eq!(
        result,
        Err(
            RelocationProjectionError::InvalidDestination(
                PlacementError::FootprintOutOfBounds {
                    level_id: origin.level_id(),
                    position: Position::new(0, 4),
                },
            ),
        ),
    );
}

#[test]
fn occupancy_delta_identifies_partial_footprint_overlap() {
    let (world, actor, origin, _) = test_world(
        Grid::new(2, 1, true),
    );

    let level = origin.level_id();

    let destination = Location::new(
        level,
        Position::new(0, 1),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let projection = project_relocation(
        &world,
        change,
    )
    .unwrap();

    let delta = projection.occupancy_delta();

    assert_eq!(delta.entity_id(), actor);

    assert_eq!(
        delta.vacated(),
        &[Location::new(level, Position::new(0, 0))],
    );

    assert_eq!(
        delta.retained(),
        &[Location::new(level, Position::new(0, 1))],
    );

    assert_eq!(
        delta.newly_occupied(),
        &[Location::new(level, Position::new(0, 2))],
    );
}

#[test]
fn occupancy_delta_distinguishes_levels() {
    let (world, actor, origin, second_level) = test_world(
        Grid::new(1, 1, true),
    );

    let destination = Location::new(
        second_level,
        origin.position(),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let projection = project_relocation(
        &world,
        change,
    )
    .unwrap();

    let delta = projection.occupancy_delta();

    assert_eq!(delta.vacated(), &[origin]);

    assert!(delta.retained().is_empty());

    assert_eq!(
        delta.newly_occupied(),
        &[destination],
    );
}

#[test]
fn occupancy_delta_supports_empty_footprints() {
    let (world, actor, origin, _) = test_world(
        Grid::new(1, 1, false),
    );

    let destination = Location::new(
        origin.level_id(),
        Position::new(0, 1),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let projection = project_relocation(
        &world,
        change,
    )
    .unwrap();

    let delta = projection.occupancy_delta();

    assert_eq!(delta.entity_id(), actor);

    assert!(delta.vacated().is_empty());
    assert!(delta.retained().is_empty());
    assert!(delta.newly_occupied().is_empty());
}

#[test]
fn occupancy_delta_respects_sparse_collision_masks() {
    let mut collision = Grid::new(3, 1, false);

    *collision
        .get_mut(Position::new(0, 0))
        .unwrap() = true;

    *collision
        .get_mut(Position::new(0, 2))
        .unwrap() = true;

    let (world, actor, origin, _) = test_world(
        collision,
    );

    let level = origin.level_id();

    let destination = Location::new(
        level,
        Position::new(0, 1),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let projection = project_relocation(
        &world,
        change,
    )
    .unwrap();

    let delta = projection.occupancy_delta();

    assert_eq!(
        delta.vacated(),
        &[
            Location::new(level, Position::new(0, 0)),
            Location::new(level, Position::new(0, 2)),
        ],
    );

    assert!(delta.retained().is_empty());

    assert_eq!(
        delta.newly_occupied(),
        &[
            Location::new(level, Position::new(0, 1)),
            Location::new(level, Position::new(0, 3)),
        ],
    );
}

#[test]
fn projected_occupancy_only_materializes_changed_cells() {
    let (mut world, actor, origin, _) = test_world(
        Grid::new(2, 1, true),
    );

    let level = origin.level_id();

    let def_id = world
        .get_entity(actor)
        .unwrap()
        .def_id();

    let other = world
        .spawn_entity(
            def_id,
            Location::new(level, Position::new(0, 2)),
        )
        .unwrap();

    let before_index = build_solid_index(&world).unwrap();

    let destination = Location::new(
        level,
        Position::new(0, 1),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let occupancy = ProjectedOccupancy::from_relocation(
        &world,
        change,
    )
    .unwrap();

    assert_eq!(occupancy.modified_cell_count(), 2);

    assert!(occupancy.entities_at(origin).next().is_none());

    assert_eq!(
        occupancy
            .entities_at(Location::new(
                level,
                Position::new(0, 1),
            ))
            .collect::<Vec<_>>(),
        vec![actor],
    );

    assert_eq!(
        occupancy
            .entities_at(Location::new(
                level,
                Position::new(0, 2),
            ))
            .collect::<Vec<_>>(),
        vec![actor, other],
    );

    assert_eq!(
        occupancy
            .entities_at(Location::new(
                level,
                Position::new(0, 3),
            ))
            .collect::<Vec<_>>(),
        vec![other],
    );

    assert_eq!(world.solid_index(), &before_index);
}

#[test]
fn projected_occupancy_preserves_other_occupants() {
    let (mut world, actor, origin, _) = test_world(
        Grid::new(1, 1, true),
    );

    let def_id = world
        .get_entity(actor)
        .unwrap()
        .def_id();

    let other = world
        .spawn_entity(def_id, origin)
        .unwrap();

    let destination = Location::new(
        origin.level_id(),
        Position::new(0, 1),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let occupancy = ProjectedOccupancy::from_relocation(
        &world,
        change,
    )
    .unwrap();

    assert_eq!(
        occupancy.entities_at(origin).collect::<Vec<_>>(),
        vec![other],
    );

    assert_eq!(
        occupancy
            .entities_at(destination)
            .collect::<Vec<_>>(),
        vec![actor],
    );

    assert_eq!(
        world
            .solid_index()
            .entities_at(origin.level_id(), origin.position())
            .collect::<Vec<_>>(),
        vec![actor, other],
    );
}

#[test]
fn projected_occupancy_supports_level_transitions() {
    let (world, actor, origin, second_level) = test_world(
        Grid::new(1, 1, true),
    );

    let destination = Location::new(
        second_level,
        origin.position(),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let occupancy = ProjectedOccupancy::from_relocation(
        &world,
        change,
    )
    .unwrap();

    assert_eq!(occupancy.modified_cell_count(), 2);

    assert!(occupancy.entities_at(origin).next().is_none());

    assert_eq!(
        occupancy
            .entities_at(destination)
            .collect::<Vec<_>>(),
        vec![actor],
    );
}

#[test]
fn projected_occupancy_supports_empty_footprints() {
    let (world, actor, origin, _) = test_world(
        Grid::new(1, 1, false),
    );

    let destination = Location::new(
        origin.level_id(),
        Position::new(0, 1),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let occupancy = ProjectedOccupancy::from_relocation(
        &world,
        change,
    )
    .unwrap();

    assert_eq!(occupancy.modified_cell_count(), 0);

    assert!(occupancy.entities_at(origin).next().is_none());

    assert!(
        occupancy.entities_at(destination).next().is_none()
    );
}

#[test]
fn multiple_relocation_projection_supports_following() {
    let (world, first, second, a, b) = test_two_actors();

    let c = Location::new(
        a.level_id(),
        Position::new(0, 2),
    );

    let changes = [
        RelocationChange::new(first, a, b).unwrap(),
        RelocationChange::new(second, b, c).unwrap(),
    ];

    let occupancy = ProjectedOccupancy::from_relocations(
        &world,
        changes,
    )
    .unwrap();

    assert!(occupancy.entities_at(a).next().is_none());

    assert_eq!(
        occupancy.entities_at(b).collect::<Vec<_>>(),
        vec![first],
    );

    assert_eq!(
        occupancy.entities_at(c).collect::<Vec<_>>(),
        vec![second],
    );

    assert_eq!(
        world.get_component::<Location>(first),
        Some(&a),
    );

    assert_eq!(
        world.get_component::<Location>(second),
        Some(&b),
    );
}

#[test]
fn multiple_relocation_projection_supports_swapping() {
    let (world, first, second, a, b) = test_two_actors();

    let first_change =
        RelocationChange::new(first, a, b).unwrap();

    let second_change =
        RelocationChange::new(second, b, a).unwrap();

    let forward = ProjectedOccupancy::from_relocations(
        &world,
        [first_change, second_change],
    )
    .unwrap();

    let reverse = ProjectedOccupancy::from_relocations(
        &world,
        [second_change, first_change],
    )
    .unwrap();

    assert_eq!(forward.modified_cell_count(), 2);
    assert_eq!(reverse.modified_cell_count(), 2);

    assert_eq!(
        forward.entities_at(a).collect::<Vec<_>>(),
        vec![second],
    );

    assert_eq!(
        forward.entities_at(b).collect::<Vec<_>>(),
        vec![first],
    );

    assert_eq!(
        forward.entities_at(a).collect::<Vec<_>>(),
        reverse.entities_at(a).collect::<Vec<_>>(),
    );

    assert_eq!(
        forward.entities_at(b).collect::<Vec<_>>(),
        reverse.entities_at(b).collect::<Vec<_>>(),
    );
}

#[test]
fn multiple_relocation_projection_preserves_shared_destinations() {
    let (world, first, second, a, b) = test_two_actors();

    let destination = Location::new(
        a.level_id(),
        Position::new(0, 2),
    );

    let changes = [
        RelocationChange::new(
            first,
            a,
            destination,
        )
        .unwrap(),

        RelocationChange::new(
            second,
            b,
            destination,
        )
        .unwrap(),
    ];

    let occupancy = ProjectedOccupancy::from_relocations(
        &world,
        changes,
    )
    .unwrap();

    assert!(occupancy.entities_at(a).next().is_none());
    assert!(occupancy.entities_at(b).next().is_none());

    assert_eq!(
        occupancy
            .entities_at(destination)
            .collect::<Vec<_>>(),
        vec![first, second],
    );
}

#[test]
fn multiple_relocation_projection_rejects_duplicate_entities() {
    let (world, first, _, a, b) = test_two_actors();

    let c = Location::new(
        a.level_id(),
        Position::new(0, 2),
    );

    let before_index = build_solid_index(&world).unwrap();

    let changes = [
        RelocationChange::new(first, a, b).unwrap(),
        RelocationChange::new(first, a, c).unwrap(),
    ];

    let result = ProjectedOccupancy::from_relocations(
        &world,
        changes,
    );

    assert!(matches!(
        result,
        Err(
            ProjectedOccupancyError::DuplicateRelocation(id)
        ) if id == first
    ));

    assert_eq!(world.solid_index(), &before_index);

    assert_eq!(
        world.get_component::<Location>(first),
        Some(&a),
    );
}

#[test]
fn multiple_relocation_projection_preserves_world_on_failure() {
    let (world, first, second, a, b) = test_two_actors();

    let invalid = Location::new(
        b.level_id(),
        Position::new(0, 10),
    );

    let before_index = build_solid_index(&world).unwrap();

    let changes = [
        RelocationChange::new(first, a, b).unwrap(),

        RelocationChange::new(
            second,
            b,
            invalid,
        )
        .unwrap(),
    ];

    let result = ProjectedOccupancy::from_relocations(
        &world,
        changes,
    );

    assert!(matches!(
        result,
        Err(ProjectedOccupancyError::Projection {
            entity_id,
            error: RelocationProjectionError::InvalidDestination(_),
        }) if entity_id == second
    ));

    assert_eq!(world.solid_index(), &before_index);

    assert_eq!(
        world.get_component::<Location>(first),
        Some(&a),
    );

    assert_eq!(
        world.get_component::<Location>(second),
        Some(&b),
    );
}

#[test]
fn empty_projected_occupancy_has_no_modified_locations() {
    let (world, _, _, _) = test_world(
        Grid::new(1, 1, true),
    );

    let occupancy = ProjectedOccupancy::new(
        world.solid_index(),
    );

    assert!(occupancy.modified_locations().is_empty());
}

#[test]
fn projected_occupancy_returns_modified_locations() {
    let (world, actor, origin, _) = test_world(
        Grid::new(2, 1, true),
    );

    let level = origin.level_id();

    let destination = Location::new(
        level,
        Position::new(0, 1),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let occupancy = ProjectedOccupancy::from_relocation(
        &world,
        change,
    )
    .unwrap();

    assert_eq!(
        occupancy.modified_locations(),
        vec![
            origin,
            Location::new(
                level,
                Position::new(0, 2),
            ),
        ],
    );
}

#[test]
fn modified_locations_are_independent_of_relocation_order() {
    let (world, first, second, a, b) = test_two_actors();

    let c = Location::new(
        a.level_id(),
        Position::new(0, 2),
    );

    let first_change =
        RelocationChange::new(first, a, c).unwrap();

    let second_change =
        RelocationChange::new(second, b, c).unwrap();

    let forward = ProjectedOccupancy::from_relocations(
        &world,
        [first_change, second_change],
    )
    .unwrap();

    let reverse = ProjectedOccupancy::from_relocations(
        &world,
        [second_change, first_change],
    )
    .unwrap();

    assert_eq!(
        forward.modified_locations(),
        vec![a, b, c],
    );

    assert_eq!(
        forward.modified_locations(),
        reverse.modified_locations(),
    );
}

#[test]
fn projected_occupancy_reports_shared_destinations() {
    let (world, first, second, a, b) = test_two_actors();

    let destination = Location::new(
        a.level_id(),
        Position::new(0, 3),
    );

    let first_change = RelocationChange::new(
        first,
        a,
        destination,
    )
    .unwrap();

    let second_change = RelocationChange::new(
        second,
        b,
        destination,
    )
    .unwrap();

    let forward = ProjectedOccupancy::from_relocations(
        &world,
        [first_change, second_change],
    )
    .unwrap();

    let reverse = ProjectedOccupancy::from_relocations(
        &world,
        [second_change, first_change],
    )
    .unwrap();

    assert_eq!(
        forward.modified_overlaps(),
        vec![ProjectedCellOverlap {
            location: destination,
            occupants: vec![first, second],
        }],
    );

    assert_eq!(
        forward.modified_overlaps(),
        reverse.modified_overlaps(),
    );
}

#[test]
fn projected_occupancy_swap_has_no_overlaps() {
    let (world, first, second, a, b) = test_two_actors();

    let changes = [
        RelocationChange::new(first, a, b).unwrap(),
        RelocationChange::new(second, b, a).unwrap(),
    ];

    let occupancy = ProjectedOccupancy::from_relocations(
        &world,
        changes,
    )
    .unwrap();

    assert!(occupancy.modified_overlaps().is_empty());
}

#[test]
fn projected_occupancy_reports_surviving_overlaps() {
    let (mut world, actor, origin, _) = test_world(
        Grid::new(1, 1, true),
    );

    let def_id = world
        .get_entity(actor)
        .unwrap()
        .def_id();

    let second = world
        .spawn_entity(def_id, origin)
        .unwrap();

    let third = world
        .spawn_entity(def_id, origin)
        .unwrap();

    let untouched = ProjectedOccupancy::new(
        world.solid_index(),
    );

    assert!(untouched.modified_overlaps().is_empty());

    let destination = Location::new(
        origin.level_id(),
        Position::new(0, 1),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let occupancy = ProjectedOccupancy::from_relocation(
        &world,
        change,
    )
    .unwrap();

    assert_eq!(
        occupancy.modified_overlaps(),
        vec![ProjectedCellOverlap {
            location: origin,
            occupants: vec![second, third],
        }],
    );
}

#[test]
fn projected_overlap_assessment_identifies_new_occupants() {
    let (world, first, second, a, b) = test_two_actors();

    let destination = Location::new(
        a.level_id(),
        Position::new(0, 3),
    );

    let changes = [
        RelocationChange::new(first, a, destination)
            .unwrap(),
        RelocationChange::new(second, b, destination)
            .unwrap(),
    ];

    let occupancy = ProjectedOccupancy::from_relocations(
        &world,
        changes,
    )
    .unwrap();

    assert_eq!(
        occupancy.assess_modified_overlaps(),
        vec![ProjectedCellOverlapAssessment {
            location: destination,
            retained_occupants: vec![],
            entering_occupants: vec![first, second],
        }],
    );
}

#[test]
fn projected_overlap_assessment_distinguishes_occupants() {
    let (mut world, first, second, a, b) =
        test_two_actors();

    let def_id = world
        .get_entity(first)
        .unwrap()
        .def_id();

    let third = world
        .spawn_entity(def_id, b)
        .unwrap();

    let change = RelocationChange::new(
        first,
        a,
        b,
    )
    .unwrap();

    let occupancy = ProjectedOccupancy::from_relocation(
        &world,
        change,
    )
    .unwrap();

    assert_eq!(
        occupancy.assess_modified_overlaps(),
        vec![ProjectedCellOverlapAssessment {
            location: b,
            retained_occupants: vec![second, third],
            entering_occupants: vec![first],
        }],
    );
}

#[test]
fn projected_overlap_assessment_preserves_existing_overlap() {
    let (mut world, actor, origin, _) = test_world(
        Grid::new(1, 1, true),
    );

    let def_id = world
        .get_entity(actor)
        .unwrap()
        .def_id();

    let second = world
        .spawn_entity(def_id, origin)
        .unwrap();

    let third = world
        .spawn_entity(def_id, origin)
        .unwrap();

    let destination = Location::new(
        origin.level_id(),
        Position::new(0, 1),
    );

    let change = RelocationChange::new(
        actor,
        origin,
        destination,
    )
    .unwrap();

    let occupancy = ProjectedOccupancy::from_relocation(
        &world,
        change,
    )
    .unwrap();

    assert_eq!(
        occupancy.assess_modified_overlaps(),
        vec![ProjectedCellOverlapAssessment {
            location: origin,
            retained_occupants: vec![second, third],
            entering_occupants: vec![],
        }],
    );
}

#[test]
fn projected_occupancy_identifies_following_dependency() {
    let (world, first, second, a, b) = test_two_actors();

    let c = Location::new(
        b.level_id(),
        Position::new(0, 3),
    );

    let changes = [
        RelocationChange::new(first, a, b).unwrap(),
        RelocationChange::new(second, b, c).unwrap(),
    ];

    let occupancy = ProjectedOccupancy::from_relocations(
        &world,
        changes,
    )
    .unwrap();

    assert_eq!(
        occupancy.relocation_dependencies(),
        vec![ProjectedCellDependency {
            location: b,
            vacating_occupants: vec![second],
            entering_occupants: vec![first],
        }],
    );
}

#[test]
fn projected_occupancy_identifies_cyclic_dependencies() {
    let (world, first, second, a, b) = test_two_actors();

    let first_change =
        RelocationChange::new(first, a, b).unwrap();

    let second_change =
        RelocationChange::new(second, b, a).unwrap();

    let forward = ProjectedOccupancy::from_relocations(
        &world,
        [first_change, second_change],
    )
    .unwrap();

    let reverse = ProjectedOccupancy::from_relocations(
        &world,
        [second_change, first_change],
    )
    .unwrap();

    assert_eq!(
        forward.relocation_dependencies(),
        vec![
            ProjectedCellDependency {
                location: a,
                vacating_occupants: vec![first],
                entering_occupants: vec![second],
            },
            ProjectedCellDependency {
                location: b,
                vacating_occupants: vec![second],
                entering_occupants: vec![first],
            },
        ],
    );

    assert_eq!(
        forward.relocation_dependencies(),
        reverse.relocation_dependencies(),
    );
}

#[test]
fn stationary_occupants_do_not_create_relocation_dependencies() {
    let (world, first, second, a, b) = test_two_actors();

    let change =
        RelocationChange::new(first, a, b).unwrap();

    let occupancy = ProjectedOccupancy::from_relocation(
        &world,
        change,
    )
    .unwrap();

    assert!(
        occupancy.relocation_dependencies().is_empty()
    );

    assert_eq!(
        occupancy.modified_overlaps(),
        vec![ProjectedCellOverlap {
            location: b,
            occupants: vec![first, second],
        }],
    );
}

