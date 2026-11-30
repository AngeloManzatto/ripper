//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::entity::EntityDef;
use super::super::sprite::SpriteCell;
use super::super::table::{Named, Table};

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

    assert_eq!(tree.id(), "base:tree");
    assert_eq!(tree.layer(), 2);
}

#[test]
fn the_size_of_an_entity_is_the_size_of_its_sprite() {
    let wide = entity("base:wide", 1, 3, 2);

    assert_eq!(wide.width(), 3);
    assert_eq!(wide.height(), 2);
    assert_eq!(wide.sprite().width(), 3);
    assert_eq!(wide.collision().height(), 2);
}

#[test]
fn an_entity_is_named_by_its_id() {
    assert_eq!(entity("base:goblin", 1, 1, 1).name(), "base:goblin");
}

#[test]
fn entities_can_be_kept_in_a_table_and_found_by_name() {
    let table = Table::new(vec![entity("base:goblin", 1, 1, 1), entity("base:tree", 2, 2, 2)]);

    assert_eq!(table.len(), 2);
    assert_eq!(table.position_of("base:tree"), Some(1));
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