//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::table::Named;

//-----------------------------------------------------
// Wave
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Wave {
    Sine, 
    Square,
    Triangle,
}

//-----------------------------------------------------
// Sound Def
//-----------------------------------------------------

/// A sound: a tone described by its wave, pitch, length and loudness.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundDef {
    /// `<pack>:<name>`, for example `base:beep`.
    pub id: String,
    pub wave: Wave,
    /// Frequency is hertz
    pub frequency: f32,
    /// Duration in milliseconds
    pub duration_ms: u32,
    /// Volume goes from 0.0 (silent) to 1.0 (full)
    pub volume: f32
}

//-----------------------------------------------------
// Sound Impl
//-----------------------------------------------------

impl Named for SoundDef {
    fn name(&self) -> &str {
        &self.id
    }
}
