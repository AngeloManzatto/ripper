//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::ids::EntityDefId;
use crate::ripper::core::position::Position;

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::LevelId;

use crate::ripper::render::frame::Cell;
use crate::ripper::render::paint::{
    paint_level,
    paint_world_level,
};

use super::fixture::world_with_paint_levels;

//-----------------------------------------------------
// World Frame Composition
//-----------------------------------------------------

#[test]
fn empty_world_level_produces_terrain_frame() {
    let (world, level_id, _) =
        world_with_paint_levels();

    let level = world.get_level(level_id).unwrap();

    let expected = paint_level(level);

    let actual = paint_world_level(
        &world,
        level_id,
    ).unwrap();

    assert_eq!(actual, expected);
    assert_eq!(actual.width(), 3);
    assert_eq!(actual.height(), 2);
}

#[test]
fn populated_world_level_composes_terrain_and_entities() {
    let (mut world, level_id, _) =
        world_with_paint_levels();

    let position = Position::new(1, 2);

    let mut expected = paint_level(
        world.get_level(level_id).unwrap()
    );

    let below = *expected.get(position).unwrap();

    world.spawn_entity(
        EntityDefId::new(0),
        Location::new(level_id, position),
    ).unwrap();

    *expected.get_mut(position).unwrap() =
        Cell::new(
            'A',
            below.fg_color,
            below.bg_color,
        );

    let actual = paint_world_level(
        &world,
        level_id,
    ).unwrap();

    assert_eq!(actual, expected);
}

#[test]
fn world_frames_distinguish_independent_levels() {
    let (mut world, level_a, level_b) =
        world_with_paint_levels();

    let position = Position::new(1, 2);

    world.spawn_entity(
        EntityDefId::new(0),
        Location::new(level_a, position),
    ).unwrap();

    world.spawn_entity(
        EntityDefId::new(1),
        Location::new(level_b, position),
    ).unwrap();

    let frame_a = paint_world_level(
        &world,
        level_a,
    ).unwrap();

    let frame_b = paint_world_level(
        &world,
        level_b,
    ).unwrap();

    assert_eq!(
        frame_a.get(position).unwrap().glyph,
        'A'
    );

    assert_eq!(
        frame_b.get(position).unwrap().glyph,
        'B'
    );
}

#[test]
fn world_painting_rejects_invalid_level_identities() {
    let (mut world, level_a, level_b) =
        world_with_paint_levels();

    let (_foreign_world, foreign_level, _) =
        world_with_paint_levels();

    let unknown_level = LevelId::new(
        level_b.namespace(),
        level_b.value() + 1,
    );

    assert!(
        paint_world_level(&world, unknown_level)
            .is_none()
    );

    assert!(
        paint_world_level(&world, foreign_level)
            .is_none()
    );

    world.remove_level(level_b).unwrap();

    assert!(
        paint_world_level(&world, level_b)
            .is_none()
    );

    assert!(
        paint_world_level(&world, level_a)
            .is_some()
    );
}