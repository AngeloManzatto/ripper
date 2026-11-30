//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::color::Color;

//-----------------------------------------------------
// SpriteCell
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SpriteCell {
    pub glyph: Option<char>,
    pub fg_color: Option<Color>,
    pub bg_color: Option<Color>,
}