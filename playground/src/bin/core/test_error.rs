//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::PathBuf;

use ripper::ripper::core::error::{FileError, format_errors};

//-----------------------------------------------------
// Main
//-----------------------------------------------------

fn main() {

    let mut dir_path = PathBuf::from("test/data");

    let file_error_1 = FileError::new(dir_path.clone(), String::from("Folder not found"));
    let file_error_2 = FileError::new(dir_path.clone(), String::from("Folder not accessible"));

    let errors = vec![file_error_1, file_error_2];

    println!("{}", format_errors(&errors));

}