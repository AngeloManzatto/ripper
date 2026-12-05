//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::defs::entity::EntityDef;
use super::super::sprite::SpriteCell;
use super::super::table::Named;

use crate::ripper::core::grid::Grid;

//-----------------------------------------------------
// Test
//-----------------------------------------------------

fn entity(id: &str, layer: u8, width: usize, height: usize) -> EntityDef {
    EntityDef::new(
        id.to_string(),
        layer,
        Grid::new(width, height, SpriteCell::default()),
        Grid::new(width, height, false),
    )
}

#[test]
fn an_entity_keeps_what_it_is_given() {
    let tree = entity("base:tree", 2, 2, 2);

    assert_eq!(tree.name(), "base:tree");
    assert_eq!(tree.layer(), 2);
}

#[test]
fn an_entity_has_the_size_of_its_sprite() {
    let wide = entity("base:wide", 1, 3, 2);

    assert_eq!(wide.sprite().width(), 3);
    assert_eq!(wide.sprite().height(), 2);
    assert_eq!(wide.collision().width(), 3);
    assert_eq!(wide.collision().height(), 2);
}

#[test]
fn an_entity_is_named_by_its_id() {
    assert_eq!(entity("base:goblin", 1, 1, 1).name(), "base:goblin");
}

#[test]
#[should_panic(expected = "same width")]
fn a_collision_grid_of_another_width_is_refused() {
    EntityDef::new(
        "base:bad".to_string(),
        1,
        Grid::new(2, 2, SpriteCell::default()),
        Grid::new(1, 2, false),
    );
}

#[test]
#[should_panic(expected = "same height")]
fn a_collision_grid_of_another_height_is_refused() {
    EntityDef::new(
        "base:bad".to_string(),
        1,
        Grid::new(2, 2, SpriteCell::default()),
        Grid::new(2, 1, false),
    );
}

#[test]
fn a_cloned_entity_is_equal_to_the_original() {
    let tree = entity("base:tree", 2, 2, 2);

    let copy = tree.clone();

    assert_eq!(tree, copy);
}

#[test]
fn entities_differ_when_their_layers_differ() {
    assert_ne!(entity("base:tree", 1, 2, 2), entity("base:tree", 2, 2, 2));
}

#[test]
fn entities_differ_when_their_collision_differs() {
    let open = entity("base:tree", 1, 1, 1);
    let blocked = EntityDef::new(
        "base:tree".to_string(),
        1,
        Grid::new(1, 1, SpriteCell::default()),
        Grid::new(1, 1, true),
    );

    assert_ne!(open, blocked);
}
