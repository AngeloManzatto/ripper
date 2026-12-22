//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::content::Registry;
use crate::ripper::core::error::FileError;
use crate::ripper::packs;

use super::dispatch::build_all;
use super::rules::validate_defs;

//-----------------------------------------------------
// Load registry
//-----------------------------------------------------

/// Loads every pack under `root` and turns them into a `Registry`.
/// On any problem, returns every error found at the first stage that failed.
pub fn load_registry(root: &Path) -> Result<Registry, Vec<FileError>> {
    // 1. Find, check and order the packs
    let packs = packs::load(root)?;

    // 2. Build every data file with the builder of its kind
    let mut errors = Vec::new();
    let built = build_all(&packs, &mut errors);
    if !errors.is_empty() {
        return Err(errors);
    }

    // 3. Rules that need every built definition at once
    validate_defs(&built, root, &mut errors);

    if !errors.is_empty() {
        return Err(errors);
    }

    // 4. Only clean definitions get this far
    Ok(Registry::new(built))
}
