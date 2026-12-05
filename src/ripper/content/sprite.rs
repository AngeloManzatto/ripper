//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::color::Color;

//-----------------------------------------------------
// SpriteCell
//-----------------------------------------------------

/// One cell of an entity's sprite.
///
/// A channel left as `None` means this cell does not set it. The default cell
/// sets nothing at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SpriteCell {
    pub glyph: Option<char>,
    pub fg_color: Option<Color>,
    pub bg_color: Option<Color>,
}
