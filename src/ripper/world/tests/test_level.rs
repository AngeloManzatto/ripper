//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use super::super::layout::LayoutError;
use super::super::level::Level;

use crate::ripper::core::position::Position;
use crate::ripper::render::paint::paint_level;
use crate::ripper::render::terminal::frame_to_text;

use crate::ripper::test_support::{WALL_ID, base_registry};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn a_level_is_built_from_a_layout() {
    let registry = Arc::new(base_registry());

    let level = Level::from_layout("#.\n.#", registry).unwrap();

    assert_eq!(level.terrain().width(), 2);
    assert_eq!(level.terrain().get(Position::new(0, 0)), Some(&WALL_ID));
}

#[test]
fn a_bad_layout_gives_the_layout_errors() {
    let registry = Arc::new(base_registry());

    let errors = Level::from_layout("#?", registry).unwrap_err();

    assert_eq!(
        errors,
        vec![LayoutError::UnknownGlyph {
            row: 0,
            col: 1,
            glyph: '?'
        }]
    );
}

#[test]
fn a_level_answers_questions_through_its_registry() {
    let registry = Arc::new(base_registry());

    let level = Level::from_layout("#.", registry).unwrap();

    let id = *level.terrain().get(Position::new(0, 0)).unwrap();

    assert!(!level.registry().get(id).walkable);
}

#[test]
fn many_levels_share_one_registry_and_do_not_copy_it() {
    let shared = Arc::new(base_registry());

    let first = Level::from_layout("#", Arc::clone(&shared)).unwrap();
    let second = Level::from_layout(".", Arc::clone(&shared)).unwrap();

    assert_eq!(Arc::strong_count(&shared), 3);
    drop(first);
    assert_eq!(Arc::strong_count(&shared), 2);
    drop(second);
    assert_eq!(Arc::strong_count(&shared), 1);
}

#[test]
fn a_level_can_be_painted_from_its_own_parts() {
    let registry = Arc::new(base_registry());

    let level = Level::from_layout("#.\n.#", registry).unwrap();

    assert_eq!(frame_to_text(&paint_level(&level)), "#.\n.#");
}
