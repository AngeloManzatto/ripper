//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use super::super::super::super::kinds::sound::build::build_sound;

use crate::ripper::content::defs::sound::{SoundDef, Wave};
use crate::ripper::core::error::FileError;

//-----------------------------------------------------
// Constants
//-----------------------------------------------------

const BEEP: &str = r#"{"wave":"square","frequency":440.0,"duration_ms":120,"volume":0.5}"#;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn build(text: &str) -> (Option<SoundDef>, Vec<FileError>) {
    let mut errors = Vec::new();
    let def = build_sound(
        text,
        String::from("base:beep"),
        Path::new("sound/beep.json"),
        &mut errors,
    );
    (def, errors)
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn a_good_file_builds_the_sound_with_the_given_id() {
    let (def, errors) = build(BEEP);

    assert!(errors.is_empty());
    assert_eq!(
        def,
        Some(SoundDef {
            id: String::from("base:beep"),
            wave: Wave::Square,
            frequency: 440.0,
            duration_ms: 120,
            volume: 0.5,
        })
    );
}

#[test]
fn every_wave_name_builds_its_wave() {
    for (name, wave) in [
        ("sine", Wave::Sine),
        ("square", Wave::Square),
        ("triangle", Wave::Triangle),
    ] {
        let text =
            format!(r#"{{"wave":"{name}","frequency":440.0,"duration_ms":120,"volume":0.5}}"#);

        let (def, errors) = build(&text);

        assert!(errors.is_empty());
        assert_eq!(def.unwrap().wave, wave);
    }
}

#[test]
fn the_optional_fields_do_not_change_the_sound() {
    let (def, errors) = build(
        r#"{"format_version":1,"description":"a beep","wave":"square","frequency":440.0,"duration_ms":120,"volume":0.5}"#,
    );

    assert!(errors.is_empty());
    assert_eq!(def.unwrap().frequency, 440.0);
}

#[test]
fn text_that_is_not_json_gives_one_error_and_no_sound() {
    let (def, errors) = build("this is not json");

    assert_eq!(def, None);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, Path::new("sound/beep.json"));
}

#[test]
fn an_unknown_wave_gives_no_sound_and_an_error_that_names_it() {
    let (def, errors) = build(r#"{"wave":"saw","frequency":440.0,"duration_ms":120,"volume":0.5}"#);

    assert_eq!(def, None);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("saw"));
}

#[test]
fn a_file_that_breaks_the_rules_gives_no_sound_and_every_error() {
    let (def, errors) = build(r#"{"wave":"sine","frequency":5.0,"duration_ms":0,"volume":2.0}"#);

    assert_eq!(def, None);
    assert_eq!(errors.len(), 3);
}

#[test]
fn errors_already_in_the_list_do_not_stop_a_good_file() {
    let mut errors = vec![FileError::new(
        Path::new("sound/other.json").to_path_buf(),
        String::from("an earlier problem"),
    )];

    let def = build_sound(
        BEEP,
        String::from("base:beep"),
        Path::new("sound/beep.json"),
        &mut errors,
    );

    assert!(def.is_some());
    assert_eq!(errors.len(), 1);
}

#[test]
fn a_bad_file_adds_its_errors_to_the_ones_already_there() {
    let mut errors = vec![FileError::new(
        Path::new("sound/other.json").to_path_buf(),
        String::from("an earlier problem"),
    )];

    let def = build_sound(
        r#"{"wave":"sine","frequency":5.0,"duration_ms":120,"volume":0.5}"#,
        String::from("base:beep"),
        Path::new("sound/beep.json"),
        &mut errors,
    );

    assert_eq!(def, None);
    assert_eq!(errors.len(), 2);
}
