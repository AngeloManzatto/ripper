//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::defs::sound::{SoundDef, Wave};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn beep() -> SoundDef {
    SoundDef {
        id: String::from("base:beep"),
        wave: Wave::Square,
        frequency: 440.0,
        duration_ms: 120,
        volume: 0.5,
    }
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn a_sound_keeps_all_its_fields() {
    let sound = beep();

    assert_eq!(sound.id, "base:beep");
    assert_eq!(sound.wave, Wave::Square);
    assert_eq!(sound.frequency, 440.0);
    assert_eq!(sound.duration_ms, 120);
    assert_eq!(sound.volume, 0.5);
}

#[test]
fn a_wave_is_copied_not_moved() {
    let first = Wave::Sine;
    let second = first;

    assert_eq!(first, second);
}

#[test]
fn the_waves_are_different_from_each_other() {
    assert_ne!(Wave::Sine, Wave::Square);
    assert_ne!(Wave::Square, Wave::Triangle);
    assert_ne!(Wave::Sine, Wave::Triangle);
}

#[test]
fn a_cloned_sound_is_equal_to_the_original() {
    let sound = beep();

    assert_eq!(sound.clone(), sound);
}

#[test]
fn sounds_differ_when_any_field_differs() {
    let base = beep();

    assert_ne!(
        base,
        SoundDef {
            wave: Wave::Sine,
            ..beep()
        }
    );
    assert_ne!(
        base,
        SoundDef {
            frequency: 880.0,
            ..beep()
        }
    );
    assert_ne!(
        base,
        SoundDef {
            volume: 1.0,
            ..beep()
        }
    );
}
