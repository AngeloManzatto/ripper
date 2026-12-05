//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashSet;
use std::path::Path;

use crate::ripper::core::error::FileError;

use super::check::{check_format_version, check_name_characters};
use super::pack::{DataFile, DataLocation, Pack};

//-----------------------------------------------------
// Load order
//-----------------------------------------------------

pub fn load_order(packs: &[Pack], errors: &mut Vec<FileError>) -> Vec<usize> {
    let mut names: HashSet<&str> = HashSet::new();
    for pack in packs {
        names.insert(pack.name.as_str());
    }

    let mut order: Vec<usize> = Vec::new();
    let mut placed: HashSet<&str> = HashSet::new();

    loop {
        let mut next: Option<usize> = None;

        for (index, pack) in packs.iter().enumerate() {
            if placed.contains(pack.name.as_str()) {
                continue;
            }

            let mut ready = true;
            for dependency in &pack.manifest.depends_on {
                let known = names.contains(dependency.as_str());
                if known && !placed.contains(dependency.as_str()) {
                    ready = false;
                }
            }
            if !ready {
                continue;
            }

            let better = match next {
                Some(best) => pack.name < packs[best].name,
                None => true,
            };
            if better {
                next = Some(index);
            }
        }

        match next {
            Some(index) => {
                placed.insert(packs[index].name.as_str());
                order.push(index);
            }
            None => break,
        }
    }

    for pack in packs {
        if !placed.contains(pack.name.as_str()) {
            errors.push(FileError::new(
                pack.dir.join("pack.json"),
                format!(
                    "the pack `{}` cannot be ordered: it is in a dependency cycle or depends on a pack that is",
                    pack.name
                ),
            ));
        }
    }

    order
}

//-----------------------------------------------------
// Validate location
//-----------------------------------------------------

pub fn validate_location(location: &DataLocation, path: &Path, errors: &mut Vec<FileError>) {
    for piece in location.name.split('/') {
        check_name_characters(piece, path, errors);
    }
}

//-----------------------------------------------------
// Validate file
//-----------------------------------------------------

pub fn validate_file(file: &DataFile, errors: &mut Vec<FileError>) {
    validate_location(&file.location, &file.path, errors);
}

//-----------------------------------------------------
// Validate dependencies exist
//-----------------------------------------------------

pub fn validate_dependencies_exist(packs: &[Pack], errors: &mut Vec<FileError>) {
    let mut names: HashSet<&str> = HashSet::new();
    for pack in packs {
        names.insert(pack.name.as_str());
    }

    for pack in packs {
        for dependency in &pack.manifest.depends_on {
            if !names.contains(dependency.as_str()) {
                errors.push(FileError::new(
                    pack.dir.join("pack.json"),
                    format!(
                        "the pack `{}` depends on `{}`, but there is no such pack",
                        pack.name, dependency
                    ),
                ));
            }
        }
    }
}

//-----------------------------------------------------
// Validate pack
//-----------------------------------------------------

pub fn validate_pack(pack: &Pack, errors: &mut Vec<FileError>) {
    let pack_path = pack.dir.join("pack.json");

    check_name_characters(&pack.name, &pack_path, errors);
    check_format_version(pack.manifest.format_version, &pack_path, errors);
}

//-----------------------------------------------------
// Validate
//-----------------------------------------------------

pub fn validate(packs: &[Pack], errors: &mut Vec<FileError>) -> Vec<usize> {
    for pack in packs {
        validate_pack(pack, errors);
        for file in &pack.data_files {
            validate_file(file, errors);
        }
    }

    validate_dependencies_exist(packs, errors);
    load_order(packs, errors)
}
