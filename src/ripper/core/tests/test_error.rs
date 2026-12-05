//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::error::{FileError, format_errors};
use std::path::PathBuf;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn new_keeps_the_path_and_the_message() {
    let path = PathBuf::from("base/wall.json");
    let message = String::from("bad glyph");
    let error = FileError::new(path, message);

    assert_eq!(error.path, PathBuf::from("base/wall.json"));
    assert_eq!(error.message, "bad glyph");
}

#[test]
fn display_shows_the_path_then_the_message() {
    let error = FileError::new(PathBuf::from("base/wall.json"), String::from("bad glyph"));

    assert_eq!(error.to_string(), "base/wall.json: bad glyph");
}

#[test]
fn format_errors_puts_one_error_per_line() {
    let errors = vec![
        FileError::new(PathBuf::from("a.json"), String::from("first")),
        FileError::new(PathBuf::from("b.json"), String::from("second")),
    ];

    assert_eq!(format_errors(&errors), "a.json: first\nb.json: second");
}

#[test]
fn format_errors_of_nothing_is_empty() {
    assert_eq!(format_errors(&[]), "");
}
