//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::fmt;
use std::path::PathBuf;

//-----------------------------------------------------
// Definition Error
//-----------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileError {
    pub path: PathBuf,
    pub message: String,
}

//-----------------------
// New
//-----------------------

impl FileError {
    pub fn new(path: PathBuf, message: String) -> FileError {
        FileError { path, message }
    }
}

//-----------------------
// Display
//-----------------------

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.message)
    }
}

//-----------------------------------------------------
// Format errors
//-----------------------------------------------------

pub fn format_errors(errors: &[FileError]) -> String {
    let mut lines: Vec<String> = Vec::new();

    for error in errors {
        lines.push(error.to_string());
    }

    lines.join("\n")
}
