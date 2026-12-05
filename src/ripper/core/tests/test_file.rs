//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::fs;
use std::path::PathBuf;

use serde::Deserialize;

use super::super::file::{read_json, read_text};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Sample {
    name: String,
    count: u32,
}

fn write_temp(name: &str, content: &[u8]) -> PathBuf {
    let path = std::env::temp_dir().join(name);
    fs::write(&path, content).unwrap();
    path
}

//-----------------------------------------------------
// Read text
//-----------------------------------------------------

#[test]
fn a_file_is_read_as_it_is() {
    let path = write_temp("ripper_core_read_text.json", b"{\"a\": 1}");

    let text = read_text(&path).unwrap();

    assert_eq!(text, "{\"a\": 1}");
}

#[test]
fn text_that_is_not_json_is_still_read() {
    let path = write_temp("ripper_core_read_not_json.json", b"this is not json");

    let text = read_text(&path).unwrap();

    assert_eq!(text, "this is not json");
}

#[test]
fn a_file_that_is_not_valid_text_is_an_error_that_names_the_file() {
    let path = write_temp("ripper_core_read_bad_utf8.json", &[0xff, 0xfe, 0xfd]);

    let error = read_text(&path).unwrap_err();

    assert_eq!(error.path, path);
    assert!(error.message.contains("cannot read"));
}

//-----------------------------------------------------
// Read json
//-----------------------------------------------------

#[test]
fn a_good_file_gives_the_value() {
    let path = std::env::temp_dir().join("ripper_core_read_json_good.json");
    fs::write(&path, r#"{"name":"a","count":2}"#).unwrap();

    let sample: Sample = read_json(&path).unwrap();

    assert_eq!(
        sample,
        Sample {
            name: String::from("a"),
            count: 2
        }
    );
}

#[test]
fn a_missing_file_is_an_error_that_names_the_file() {
    let path = std::env::temp_dir().join("ripper_core_read_json_missing.json");
    let _ = fs::remove_file(&path);

    let error = read_json::<Sample>(&path).unwrap_err();

    assert_eq!(error.path, path);
    assert!(error.message.contains("cannot read"));
}

#[test]
fn a_file_with_bad_json_is_an_error_that_names_the_file() {
    let path = std::env::temp_dir().join("ripper_core_read_json_bad.json");
    fs::write(&path, "not json").unwrap();

    let error = read_json::<Sample>(&path).unwrap_err();

    assert_eq!(error.path, path);
    assert!(error.message.contains("invalid definition"));
}
