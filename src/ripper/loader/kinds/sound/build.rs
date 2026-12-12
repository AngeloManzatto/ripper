//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::core::error::FileError;
use crate::ripper::core::file::parse_json;

use crate::ripper::content::defs::sound::{SoundDef, Wave};

use super::check::validate_sound;
use super::raw::{SoundRaw, WaveRaw};

//-----------------------------------------------------
// Build
//-----------------------------------------------------

pub fn build_sound(
    text: &str,
    id: String,
    path: &Path,
    errors: &mut Vec<FileError>,
) -> Option<SoundDef> {

    let raw: SoundRaw = match parse_json(text, path) {
        Ok(raw) => raw,
        Err(error) => {
            errors.push(error);
            return None;
        }
    };

    let before = errors.len();

    // Validate
    validate_sound(&raw, path, errors);

    if errors.len() > before {
        return None;
    }

    // Construct validated sound.
    let wave = match raw.wave {
        WaveRaw::Sine => Wave::Sine,
        WaveRaw::Square => Wave::Square,
        WaveRaw::Triangle => Wave::Triangle
    };

    Some(SoundDef{ 
        id, 
        wave, 
        frequency: raw.frequency, 
        duration_ms: raw.duration_ms, 
        volume: raw.volume
    }) 
}