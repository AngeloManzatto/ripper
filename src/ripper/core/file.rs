//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::fs;
use std::path::Path;

use super::error::FileError;
use serde::de::DeserializeOwned;

//-----------------------------------------------------
// Read text
//-----------------------------------------------------

/// Opens a file as text. The error names the file.
pub fn read_text(path: &Path) -> Result<String, FileError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) => Err(FileError::new(
            path.to_path_buf(),
            format!("cannot read the file: {error}"),
        )),
    }
}

//-----------------------------------------------------
// Parse json
//-----------------------------------------------------

/// Turns json text into a value of type `T`. The error names the file the
/// text came from, and carries serde's own message (field name, line, column).
pub fn parse_json<T: DeserializeOwned>(text: &str, path: &Path) -> Result<T, FileError> {
    match serde_json::from_str::<T>(text) {
        Ok(value) => Ok(value),
        Err(error) => Err(FileError::new(
            path.to_path_buf(),
            format!("invalid definition: {error}"),
        )),
    }
}

//-----------------------------------------------------
// Read json
//-----------------------------------------------------

/// Reads a file and turns its json text into a value of type `T`.
/// The error names the file, whether it could not be read or could not be parsed.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, FileError> {
    let text = read_text(path)?;
    parse_json(&text, path)
}
