//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use serde::Deserialize;

//-----------------------------------------------------
// WaveRaw
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WaveRaw {
    Sine,
    Square,
    Triangle,
}

//-----------------------------------------------------
// Sound Raw
//-----------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoundRaw {
    pub format_version: Option<u32>,
    pub description: Option<String>,
    pub wave: WaveRaw,
    pub frequency: f32,
    pub duration_ms: u32,
    pub volume: f32,
}
