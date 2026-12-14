//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::fixture::world_with_paint_levels;

use crate::ripper::content::ids::EntityDefId;

use crate::ripper::core::position::Position;

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::LevelId;

use crate::ripper::render::frame::blank_frame;
use crate::ripper::render::paint::paint_entities;

//-----------------------------------------------------
// Entity Painting
//-----------------------------------------------------

#[test]
fn higher_layer_is_painted_last() {
    let (mut world, level_id, _) =
        world_with_paint_levels();

    let position = Position::new(1, 2);
    let location = Location::new(level_id, position);

    // Spawn the higher-layer entity first.
    world.spawn_entity(
        EntityDefId::new(2),
        location,
    ).unwrap();

    // Spawn the lower-layer entity afterwards.
    world.spawn_entity(
        EntityDefId::new(0),
        location,
    ).unwrap();

    let mut frame = blank_frame(3, 2);

    paint_entities(&mut frame, &world, level_id);

    assert_eq!(
        frame.get(position).unwrap().glyph,
        'H'
    );
}

#[test]
fn equal_layers_are_painted_in_identity_order() {
    let (mut world, level_id, _) =
        world_with_paint_levels();

    let position = Position::new(1, 2);
    let location = Location::new(level_id, position);

    let first = world.spawn_entity(
        EntityDefId::new(1),
        location,
    ).unwrap();

    let second = world.spawn_entity(
        EntityDefId::new(0),
        location,
    ).unwrap();

    assert!(first.value() < second.value());

    let mut frame = blank_frame(3, 2);

    paint_entities(&mut frame, &world, level_id);

    assert_eq!(
        frame.get(position).unwrap().glyph,
        'A'
    );
}

#[test]
fn entity_painting_respects_level_boundaries() {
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

    let mut frame_a = blank_frame(3, 2);
    let mut frame_b = blank_frame(3, 2);

    paint_entities(&mut frame_a, &world, level_a);
    paint_entities(&mut frame_b, &world, level_b);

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
fn painting_empty_or_unknown_level_preserves_frame() {
    let (mut world, level_a, level_b) =
        world_with_paint_levels();

    world.spawn_entity(
        EntityDefId::new(0),
        Location::new(
            level_a,
            Position::new(1, 2),
        ),
    ).unwrap();

    let unknown_level = LevelId::new(
        level_b.namespace(),
        level_b.value() + 1,
    );

    let mut frame = blank_frame(3, 2);

    paint_entities(&mut frame, &world, level_b);

    assert_eq!(frame, blank_frame(3, 2));

    paint_entities(
        &mut frame,
        &world,
        unknown_level,
    );

    assert_eq!(frame, blank_frame(3, 2));
}