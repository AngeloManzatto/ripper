//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::fs;
use std::path::{Path, PathBuf};

use super::locate::locate_file_data;
use super::pack::{DataFile, Pack, PackManifest};

use crate::ripper::core::error::FileError;
use crate::ripper::core::file::read_json;

//-----------------------------------------------------
// Sorted entries
//-----------------------------------------------------

pub fn sorted_entries(dir: &Path) -> Result<Vec<PathBuf>, FileError> {
    // Directory folder
    let read = match fs::read_dir(dir) {
        Ok(read) => read,
        Err(error) => {
            return Err(FileError::new(
                dir.to_path_buf(),
                format!("cannot read the folder: {error}"),
            ));
        }
    };

    // Load paths from directory folder
    let mut paths = Vec::new();
    for entry in read {
        match entry {
            Ok(entry) => paths.push(entry.path()),
            Err(error) => {
                return Err(FileError::new(
                    dir.to_path_buf(),
                    format!("cannot read a folder entry: {error}"),
                ));
            }
        }
    }

    // Sort paths
    paths.sort();
    Ok(paths)
}

//-----------------------------------------------------
// Read Pack
//-----------------------------------------------------

pub fn read_pack(path: &Path) -> Result<PackManifest, FileError> {
    read_json(path)
}

//-----------------------------------------------------
// Collect files
//-----------------------------------------------------

pub fn collect_files(dir: &Path, found: &mut Vec<PathBuf>, errors: &mut Vec<FileError>) {
    let entries = match sorted_entries(dir) {
        Ok(entries) => entries,
        Err(error) => {
            errors.push(error);
            return;
        }
    };

    for path in entries {
        if path.is_dir() {
            collect_files(&path, found, errors);
        } else {
            found.push(path);
        }
    }
}

//-----------------------------------------------------
// Find files
//-----------------------------------------------------

pub fn find_files(dir: &Path) -> Result<Vec<PathBuf>, Vec<FileError>> {
    let mut found = Vec::new();
    let mut errors = Vec::new();

    collect_files(dir, &mut found, &mut errors);

    if errors.is_empty() {
        Ok(found)
    } else {
        Err(errors)
    }
}

//-----------------------------------------------------
// Load pack
//-----------------------------------------------------

pub fn load_pack(dir: &Path) -> Result<Pack, Vec<FileError>> {
    // The pack's name is its folder's name
    let name = match dir.file_name().and_then(|folder| folder.to_str()) {
        Some(name) => String::from(name),
        None => {
            return Err(vec![FileError::new(
                dir.to_path_buf(),
                String::from("the pack folder name is not valid text"),
            )]);
        }
    };

    // Pack json file
    let pack_path = dir.join("pack.json");

    // Check if file exists
    if !pack_path.is_file() {
        return Err(vec![FileError::new(
            dir.to_path_buf(),
            String::from("the pack folder has no pack.json"),
        )]);
    }

    let mut errors = Vec::new();

    // Load the pack.json manifest
    let manifest = match read_pack(&pack_path) {
        Ok(manifest) => Some(manifest),
        Err(error) => {
            errors.push(error);
            None
        }
    };

    // Get every path inside the pack folder
    let paths = match find_files(dir) {
        Ok(paths) => paths,
        Err(found_errors) => {
            errors.extend(found_errors);
            Vec::new()
        }
    };

    let mut data_files = Vec::new();

    for path in paths {
        // Ignore base pack.json
        if path == pack_path {
            continue;
        }

        // Where the file sits inside its pack: terrain/ground/rock.json
        let relative = match path.strip_prefix(dir) {
            Ok(relative) => relative,
            Err(_) => {
                errors.push(FileError::new(
                    path.clone(),
                    String::from("the file is not inside its pack folder"),
                ));
                continue;
            }
        };

        // Kind and name come from the path. The file is not opened here:
        // the handler of its kind does that.
        let location = match locate_file_data(relative) {
            Ok(location) => location,
            Err(message) => {
                errors.push(FileError::new(path.clone(), message));
                continue;
            }
        };

        data_files.push(DataFile { path, location });
    }

    let manifest = match manifest {
        Some(manifest) => manifest,
        None => return Err(errors),
    };

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(Pack {
        dir: dir.to_path_buf(),
        name,
        manifest,
        data_files,
    })
}

//-----------------------------------------------------
// Load all packs
//-----------------------------------------------------

pub fn load_all_packs(root: &Path) -> Result<Vec<Pack>, Vec<FileError>> {
    let entries = match sorted_entries(root) {
        Ok(entries) => entries,
        Err(error) => return Err(vec![error]),
    };

    let mut packs = Vec::new();
    let mut errors = Vec::new();

    for path in entries {
        if !path.is_dir() {
            continue;
        }
        match load_pack(&path) {
            Ok(pack) => packs.push(pack),
            Err(pack_errors) => errors.extend(pack_errors),
        }
    }

    if errors.is_empty() {
        Ok(packs)
    } else {
        Err(errors)
    }
}
