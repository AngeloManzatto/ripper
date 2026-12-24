//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::{Path, PathBuf};

use super::super::super::super::kinds::sound::check::{
    MAX_DURATION_MS, MAX_FREQUENCY, MIN_FREQUENCY, validate_sound,
};
use super::super::super::super::kinds::sound::raw::{SoundRaw, WaveRaw};

use crate::ripper::core::error::FileError;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn raw() -> SoundRaw {
    SoundRaw {
        format_version: None,
        description: None,
        wave: WaveRaw::Square,
        frequency: 440.0,
        duration_ms: 120,
        volume: 0.5,
    }
}

fn check(raw: &SoundRaw) -> Vec<FileError> {
    let mut errors = Vec::new();
    validate_sound(raw, Path::new("sound/beep.json"), &mut errors);
    errors
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn a_good_sound_has_no_errors() {
    assert!(check(&raw()).is_empty());
}

#[test]
fn the_limits_themselves_are_allowed() {
    for frequency in [MIN_FREQUENCY, MAX_FREQUENCY] {
        assert!(check(&SoundRaw { frequency, ..raw() }).is_empty());
    }
    for duration_ms in [1, MAX_DURATION_MS] {
        assert!(
            check(&SoundRaw {
                duration_ms,
                ..raw()
            })
            .is_empty()
        );
    }
    for volume in [0.0, 1.0] {
        assert!(check(&SoundRaw { volume, ..raw() }).is_empty());
    }
}

#[test]
fn a_frequency_outside_the_range_is_an_error_that_shows_it() {
    for frequency in [MIN_FREQUENCY - 1.0, MAX_FREQUENCY + 1.0, 0.0, -440.0] {
        let errors = check(&SoundRaw { frequency, ..raw() });

        assert_eq!(errors.len(), 1, "frequency {frequency}");
        assert!(errors[0].message.contains("frequency"));
    }
}

#[test]
fn a_frequency_that_is_not_a_number_or_infinite_is_an_error() {
    for frequency in [f32::NAN, f32::INFINITY] {
        assert_eq!(check(&SoundRaw { frequency, ..raw() }).len(), 1);
    }
}

#[test]
fn a_duration_outside_the_range_is_an_error_that_names_the_field() {
    for duration_ms in [0, MAX_DURATION_MS + 1] {
        let errors = check(&SoundRaw {
            duration_ms,
            ..raw()
        });

        assert_eq!(errors.len(), 1, "duration {duration_ms}");
        assert!(errors[0].message.contains("duration_ms"));
    }
}

#[test]
fn a_volume_outside_the_range_is_an_error_that_names_the_field() {
    for volume in [-0.1, 1.1, 7.0, f32::NAN] {
        let errors = check(&SoundRaw { volume, ..raw() });

        assert_eq!(errors.len(), 1, "volume {volume}");
        assert!(errors[0].message.contains("volume"));
    }
}

#[test]
fn an_error_shows_the_bad_value_and_names_the_file() {
    let errors = check(&SoundRaw {
        volume: 7.0,
        ..raw()
    });

    assert!(errors[0].message.contains('7'));
    assert_eq!(errors[0].path, PathBuf::from("sound/beep.json"));
}

#[test]
fn an_unsupported_format_version_is_an_error() {
    let errors = check(&SoundRaw {
        format_version: Some(99),
        ..raw()
    });

    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("format_version 99"));
}

#[test]
fn every_problem_is_reported_together() {
    let errors = check(&SoundRaw {
        frequency: 5.0,
        duration_ms: 0,
        volume: 2.0,
        ..raw()
    });

    assert_eq!(errors.len(), 3);
}
