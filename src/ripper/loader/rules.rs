//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashMap;
use std::path::Path;

use crate::ripper::content::RegistryDefs;
use crate::ripper::content::defs::terrain::TerrainDef;
use crate::ripper::core::error::FileError;

//-----------------------------------------------------
// Constants
//-----------------------------------------------------

use crate::ripper::content::ids::MAX_DEFS_PER_KIND;

//-----------------------------------------------------
// Validate unique glyphs
//-----------------------------------------------------

/// No two terrains may use the same glyph, because the glyph is how a map
/// text finds its terrain. Terrains without a glyph never conflict.
pub fn validate_unique_glyphs(terrains: &[TerrainDef], root: &Path, errors: &mut Vec<FileError>) {
    let mut seen: HashMap<char, &str> = HashMap::new();

    for terrain in terrains {
        if let Some(glyph) = terrain.glyph {
            match seen.get(&glyph).copied() {
                Some(first) => {
                    errors.push(FileError::new(
                        root.to_path_buf(),
                        format!(
                            "the terrains `{first}` and `{}` both use the glyph {glyph:?}",
                            terrain.id
                        ),
                    ));
                }
                None => {
                    seen.insert(glyph, terrain.id.as_str());
                }
            }
        }
    }
}

//-----------------------------------------------------
// Check count
//-----------------------------------------------------

/// A kind can hold at most `MAX_DEFS_PER_KIND` definitions, because an id
/// is a `u16`. Too many is a data problem, so it is reported as an error.
pub fn check_count(kind: &str, count: usize, root: &Path, errors: &mut Vec<FileError>) {
    if count > MAX_DEFS_PER_KIND {
        errors.push(FileError::new(
            root.to_path_buf(),
            format!(
                "there are {count} {kind} definitions, but at most {MAX_DEFS_PER_KIND} are supported"
            ),
        ));
    }
}

pub fn check_counts(defs: &RegistryDefs, root: &Path, errors: &mut Vec<FileError>) 
{
    let counts = [
        ("terrain", defs.terrains.len()),
        ("entity", defs.entities.len()),
        ("sound", defs.sounds.len()),
        ("event", defs.events.len()),
        ("action", defs.actions.len()),
    ];

    for (kind, count) in counts {
        check_count(kind, count, root, errors);
    }
}

//-----------------------------------------------------
// Validate Definitions
//-----------------------------------------------------

pub fn validate_defs(defs: &RegistryDefs, root: &Path, errors: &mut Vec<FileError>) {
    check_counts(defs, root, errors);
    validate_unique_glyphs(&defs.terrains, root, errors);
}
