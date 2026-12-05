//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::grid::Grid;

use super::super::sprite::SpriteCell;
use super::super::table::Named;

//-----------------------------------------------------
// Entity Def
//-----------------------------------------------------

/// A kind of thing that exists on a level: how it looks and where it blocks.
///
/// The sprite and the collision grid always have the same size, so the fields
/// are private and `new` checks it.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// Builds an entity definition.
    ///
    /// Panics if the collision grid is not the same size as the sprite grid.
    pub fn new(
        id: String,
        layer: u8,
        sprite: Grid<SpriteCell>,
        collision: Grid<bool>,
    ) -> EntityDef {
        assert_eq!(
            sprite.width(),
            collision.width(),
            "the collision grid must have the same width as the sprite grid"
        );
        assert_eq!(
            sprite.height(),
            collision.height(),
            "the collision grid must have the same height as the sprite grid"
        );

        EntityDef {
            id,
            layer,
            sprite,
            collision,
        }
    }

    /// The drawing layer this entity belongs to.
    pub fn layer(&self) -> u8 {
        self.layer
    }

    /// What each cell of the entity looks like.
    pub fn sprite(&self) -> &Grid<SpriteCell> {
        &self.sprite
    }

    /// Which cells of the entity block movement.
    pub fn collision(&self) -> &Grid<bool> {
        &self.collision
    }
}

impl Named for EntityDef {
    fn name(&self) -> &str {
        &self.id
    }
}
