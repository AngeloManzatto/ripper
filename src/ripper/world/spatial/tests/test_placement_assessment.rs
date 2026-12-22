//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::content::{Registry, RegistryDefs};
use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::ids::EntityDefId;
use crate::ripper::content::sprite::SpriteCell;

use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;

use crate::ripper::test_support::{empty, wall};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::LevelId;
use crate::ripper::world::level::Level;
use crate::ripper::world::world::{World, PlacementError};

use crate::ripper::world::spatial::collision::{
    EntityOverlap,
    TerrainObstruction,
};

use crate::ripper::world::spatial::placement::{
    assess_placement,
    PlacementAssessmentError,
};

//-----------------------------------------------------
// Test fixture
//-----------------------------------------------------

fn assessment_test_world() -> (
    World,
    LevelId,
    EntityDefId,
    EntityDefId,
) {
    let registry = Arc::new(Registry::new(RegistryDefs {
        terrains: vec![empty(), wall()],
        entities: vec![
            EntityDef::new(
                String::from("test:solid"),
                1,
                Grid::new(2, 1, SpriteCell::default()),
                Grid::new(2, 1, true),
            ),
            EntityDef::new(
                String::from("test:plate"),
                1,
                Grid::new(1, 1, SpriteCell::default()),
                Grid::new(1, 1, false),
            ),
        ],
        ..Default::default()
    }));

    let solid_id = registry
        .id_of::<EntityDef>("test:solid")
        .unwrap();

    let plate_id = registry
        .id_of::<EntityDef>("test:plate")
        .unwrap();

    let level = Level::from_layout(
        "..#.\n.##.\n....",
        Arc::clone(&registry),
    )
    .unwrap();

    let mut world = World::new(registry);

    let level_id = world.add_level(level).unwrap();

    (world, level_id, solid_id, plate_id)
}

#[test]
fn assessment_reports_clear_placement() {
    let (world, level, solid_id, _) =
        assessment_test_world();

    let location = Location::new(
        level,
        Position::new(2, 0),
    );

    let assessment = assess_placement(
        &world,
        solid_id,
        location,
        None,
    )
    .unwrap();

    assert_eq!(assessment.def_id, solid_id);
    assert_eq!(assessment.location, location);

    assert_eq!(
        assessment.solid_cells,
        vec![
            Position::new(2, 0),
            Position::new(2, 1),
        ]
    );

    assert!(assessment.terrain_obstructions.is_empty());
    assert!(assessment.entity_overlaps.is_empty());
}

#[test]
fn assessment_reports_terrain_and_entity_overlaps() {
    let (mut world, level, solid_id, _) =
        assessment_test_world();

    let original_location = Location::new(
        level,
        Position::new(0, 0),
    );

    let entity = world
        .spawn_entity(solid_id, original_location)
        .unwrap();

    let candidate = Location::new(
        level,
        Position::new(0, 1),
    );

    let assessment = assess_placement(
        &world,
        solid_id,
        candidate,
        None,
    )
    .unwrap();

    let wall_position = Position::new(0, 2);

    let wall_id = *world
        .get_level(level)
        .unwrap()
        .terrain()
        .get(wall_position)
        .unwrap();

    assert_eq!(
        assessment.terrain_obstructions,
        vec![TerrainObstruction {
            position: wall_position,
            def_id: wall_id,
        }]
    );

    assert_eq!(
        assessment.entity_overlaps,
        vec![EntityOverlap {
            entity_id: entity,
            position: Position::new(0, 1),
        }]
    );

    assert_eq!(world.entity_count(), 1);
    assert_eq!(world.solid_index().entity_count(), 1);

    assert_eq!(
        world.get_component::<Location>(entity),
        Some(&original_location)
    );
}

#[test]
fn assessment_reports_multiple_terrain_obstructions() {
    let (world, level, solid_id, _) =
        assessment_test_world();

    let location = Location::new(
        level,
        Position::new(1, 1),
    );

    let assessment = assess_placement(
        &world,
        solid_id,
        location,
        None,
    )
    .unwrap();

    assert_eq!(assessment.terrain_obstructions.len(), 2);
    assert!(assessment.entity_overlaps.is_empty());
}

#[test]
fn assessment_excludes_requested_entity() {
    let (mut world, level, solid_id, _) =
        assessment_test_world();

    let entity = world
        .spawn_entity(
            solid_id,
            Location::new(level, Position::new(0, 0)),
        )
        .unwrap();

    let candidate = Location::new(
        level,
        Position::new(0, 1),
    );

    let assessment = assess_placement(
        &world,
        solid_id,
        candidate,
        Some(entity),
    )
    .unwrap();

    assert!(assessment.entity_overlaps.is_empty());
    assert_eq!(assessment.terrain_obstructions.len(), 1);
}

#[test]
fn assessment_handles_non_solid_entities() {
    let (world, level, _, plate_id) =
        assessment_test_world();

    let location = Location::new(
        level,
        Position::new(0, 2),
    );

    let assessment = assess_placement(
        &world,
        plate_id,
        location,
        None,
    )
    .unwrap();

    assert!(assessment.solid_cells.is_empty());
    assert!(assessment.terrain_obstructions.is_empty());
    assert!(assessment.entity_overlaps.is_empty());
}

#[test]
fn assessment_rejects_invalid_geometry() {
    let (world, level, solid_id, _) =
        assessment_test_world();

    let location = Location::new(
        level,
        Position::new(0, 3),
    );

    let result = assess_placement(
        &world,
        solid_id,
        location,
        None,
    );

    assert!(matches!(
        result,
        Err(
            PlacementAssessmentError::InvalidPlacement(
                PlacementError::FootprintOutOfBounds {
                    level_id,
                    position,
                }
            )
        ) if level_id == level
            && position == Position::new(0, 4)
    ));
}