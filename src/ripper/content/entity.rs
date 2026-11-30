//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::grid::Grid;

use super::sprite::SpriteCell;
use super::table::Named;

//-----------------------------------------------------
// Entity Def
//-----------------------------------------------------

#[derive(Debug)]
pub struct EntityDef {
    id: String,
    layer: u8,
    sprite: Grid<SpriteCell>,
    collision: Grid<bool>,
}

//-----------------------------------------------------
// Entity Impl
//-----------------------------------------------------

impl EntityDef {

    pub fn new(id: String, layer: u8, sprite: Grid<SpriteCell>, collision: Grid<bool>) -> EntityDef {

        assert_eq!(sprite.width(), collision.width(),
                "the collision grid must have the same width as the sprite grid");
        assert_eq!(sprite.height(), collision.height(),
                "the collision grid must have the same height as the sprite grid");

        EntityDef { id, layer, sprite, collision }
    }

    pub fn id(&self) -> &str { &self.id }
    pub fn layer(&self) -> u8 { self.layer }
    pub fn sprite(&self) -> &Grid<SpriteCell> { &self.sprite }
    pub fn collision(&self) -> &Grid<bool> { &self.collision }
    pub fn width(&self) -> usize { self.sprite.width() }
    pub fn height(&self) -> usize { self.sprite.height() }
}

impl Named for EntityDef {
    fn name(&self) -> &str {
        &self.id
    }
}