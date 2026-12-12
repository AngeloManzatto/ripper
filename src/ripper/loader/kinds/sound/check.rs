//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use super::raw::SoundRaw;

use crate::ripper::core::error::FileError;
use crate::ripper::packs::check::{check_format_version};

//-----------------------------------------------------
// Globals
//-----------------------------------------------------

pub const MIN_FREQUENCY: f32 = 20.0;
pub const MAX_FREQUENCY: f32 = 20000.0;

pub const MIN_DURATION_MS: u32 = 1;
pub const MAX_DURATION_MS: u32 = 10_000;

pub const MIN_VOLUME: f32 = 0.0;
pub const MAX_VOLUME: f32 = 1.0;

//-----------------------------------------------------
// Checks
//-----------------------------------------------------

fn check_frequency(frequency: f32, path: &Path, errors: &mut Vec<FileError>) {

    if frequency.is_nan() {
        errors.push(FileError::new(
            path.to_path_buf(),
            format!("frequency {frequency} must be a valid number"),
        ));
    } else if !(MIN_FREQUENCY..=MAX_FREQUENCY).contains(&frequency) {
        errors.push(FileError::new(
            path.to_path_buf(),
            format!("frequency {frequency} is not allowed: use between {MIN_FREQUENCY} and {MAX_FREQUENCY}"),
        ));
    }
}

fn check_duration(duration_ms: u32, path: &Path, errors: &mut Vec<FileError>) {
    if !(MIN_DURATION_MS..=MAX_DURATION_MS).contains(&duration_ms) {
        errors.push(FileError::new(
            path.to_path_buf(),
            format!("duration_ms {duration_ms} is not allowed: use between {MIN_DURATION_MS} and {MAX_DURATION_MS}"),
        ));
    }
}

fn check_volume(volume: f32, path: &Path, errors: &mut Vec<FileError>) {

    if volume.is_nan() {
        errors.push(FileError::new(
            path.to_path_buf(),
            format!("volume {volume} must be a valid number"),
        ));
    }  else if !(MIN_VOLUME..=MAX_VOLUME).contains(&volume) {
        errors.push(FileError::new(
            path.to_path_buf(),
            format!("volume {volume} is not allowed: use between {MIN_VOLUME} and {MAX_VOLUME}"),
        ));
    }
}


//-----------------------------------------------------
// Validate
//-----------------------------------------------------

pub fn validate_sound(raw: &SoundRaw, path: &Path, errors: &mut Vec<FileError>) {
    check_format_version(raw.format_version, path, errors);
    check_frequency(raw.frequency, path, errors);
    check_duration(raw.duration_ms, path, errors);
    check_volume(raw.volume, path, errors);
}