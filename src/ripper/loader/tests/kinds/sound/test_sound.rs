//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::super::super::kinds::sound::raw::{SoundRaw, WaveRaw};

//-----------------------------------------------------
// Constants
//-----------------------------------------------------

const BEEP: &str = r#"{"wave":"square","frequency":440.0,"duration_ms":120,"volume":0.5}"#;

//-----------------------------------------------------
// Helper
//-----------------------------------------------------

fn parse(text: &str) -> Result<SoundRaw, serde_json::Error> {
    serde_json::from_str(text)
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn a_complete_sound_is_accepted() {
    let raw = parse(BEEP).unwrap();

    assert_eq!(raw.wave, WaveRaw::Square);
    assert_eq!(raw.frequency, 440.0);
    assert_eq!(raw.duration_ms, 120);
    assert_eq!(raw.volume, 0.5);
}

#[test]
fn the_optional_fields_default_to_nothing() {
    let raw = parse(BEEP).unwrap();

    assert_eq!(raw.format_version, None);
    assert_eq!(raw.description, None);
}

#[test]
fn the_optional_fields_are_read_when_present() {
    let raw = parse(
        r#"{"format_version":1,"description":"a beep","wave":"sine","frequency":1.0,"duration_ms":1,"volume":0.0}"#,
    )
    .unwrap();

    assert_eq!(raw.format_version, Some(1));
    assert_eq!(raw.description, Some(String::from("a beep")));
}

#[test]
fn every_wave_name_is_accepted() {
    for (name, wave) in [
        ("sine", WaveRaw::Sine),
        ("square", WaveRaw::Square),
        ("triangle", WaveRaw::Triangle),
    ] {
        let text = format!(r#"{{"wave":"{name}","frequency":1.0,"duration_ms":1,"volume":1.0}}"#);

        assert_eq!(parse(&text).unwrap().wave, wave);
    }
}

#[test]
fn a_whole_number_frequency_is_accepted() {
    let raw = parse(r#"{"wave":"sine","frequency":440,"duration_ms":1,"volume":1.0}"#).unwrap();

    assert_eq!(raw.frequency, 440.0);
}

#[test]
fn values_out_of_range_are_not_judged_here() {
    let raw = parse(r#"{"wave":"sine","frequency":-5.0,"duration_ms":0,"volume":7.0}"#).unwrap();

    assert_eq!(raw.volume, 7.0);
}

#[test]
fn each_missing_field_is_an_error_that_names_it() {
    for field in ["wave", "frequency", "duration_ms", "volume"] {
        let text = match field {
            "wave" => r#"{"frequency":1.0,"duration_ms":1,"volume":1.0}"#,
            "frequency" => r#"{"wave":"sine","duration_ms":1,"volume":1.0}"#,
            "duration_ms" => r#"{"wave":"sine","frequency":1.0,"volume":1.0}"#,
            _ => r#"{"wave":"sine","frequency":1.0,"duration_ms":1}"#,
        };

        let error = parse(text).unwrap_err();

        assert!(error.to_string().contains(field), "got: {error}");
    }
}

#[test]
fn an_unknown_wave_is_an_error_that_names_it() {
    let error =
        parse(r#"{"wave":"saw","frequency":1.0,"duration_ms":1,"volume":1.0}"#).unwrap_err();

    assert!(
        error.to_string().contains("unknown variant"),
        "got: {error}"
    );
    assert!(error.to_string().contains("saw"), "got: {error}");
}

#[test]
fn a_wave_name_with_a_capital_is_refused() {
    assert!(parse(r#"{"wave":"Square","frequency":1.0,"duration_ms":1,"volume":1.0}"#).is_err());
}

#[test]
fn an_unknown_field_is_an_error_that_names_it() {
    let error =
        parse(r#"{"wave":"sine","frequency":1.0,"duration_ms":1,"volume":1.0,"echo":true}"#)
            .unwrap_err();

    assert!(error.to_string().contains("unknown field"), "got: {error}");
    assert!(error.to_string().contains("echo"), "got: {error}");
}

#[test]
fn a_frequency_that_is_text_is_an_error() {
    assert!(parse(r#"{"wave":"sine","frequency":"loud","duration_ms":1,"volume":1.0}"#).is_err());
}

#[test]
fn a_negative_duration_is_an_error() {
    assert!(parse(r#"{"wave":"sine","frequency":1.0,"duration_ms":-5,"volume":1.0}"#).is_err());
}

#[test]
fn a_duration_with_decimals_is_an_error() {
    assert!(parse(r#"{"wave":"sine","frequency":1.0,"duration_ms":1.5,"volume":1.0}"#).is_err());
}
