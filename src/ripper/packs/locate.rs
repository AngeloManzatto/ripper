//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::pack::{DataLocation, Kind};
use std::path::Path;

//-----------------------------------------------------
// Locate
//-----------------------------------------------------

pub fn locate_file_data(relative: &Path) -> Result<DataLocation, String> {
    // 1. Every piece of the path must be valid text.
    let mut pieces: Vec<&str> = Vec::new();
    for piece in relative.iter() {
        match piece.to_str() {
            Some(text) => pieces.push(text),
            None => {
                return Err(format!("the path {} is not valid text", relative.display()));
            }
        }
    }

    // 2. A kind folder and a file are the minimum: anything shorter sits at the pack root.
    if pieces.len() < 2 {
        return Err(String::from("only pack.json is allowed at the pack root"));
    }

    // 3. The first piece is the kind folder.
    let kind = match Kind::from_folder(pieces[0]) {
        Some(kind) => kind,
        None => return Err(format!("unknown kind folder '{}'", pieces[0])),
    };

    // 4. The last piece is the file: it must end in .json and have a name before it.
    let last = pieces[pieces.len() - 1];
    let stem = match last.strip_suffix(".json") {
        Some(stem) => stem,
        None => return Err(format!("'{last}' is not a .json file")),
    };
    if stem.is_empty() {
        return Err(format!("'{last}' has no name before .json"));
    }

    // 5. Name = folders between the kind and the file, then the file name, joined by '/'.
    let mut parts: Vec<&str> = pieces[1..pieces.len() - 1].to_vec();
    parts.push(stem);

    Ok(DataLocation {
        kind,
        name: parts.join("/"),
    })
}
