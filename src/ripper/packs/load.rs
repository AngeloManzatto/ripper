//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::Path;

use crate::ripper::core::error::FileError;

use super::pack::Pack;
use super::read::load_all_packs;
use super::validate::validate;

//-----------------------------------------------------
// Load
//-----------------------------------------------------

/// Reads every pack under `root`, checks them, and returns them in load order:
/// a pack always comes after the packs it depends on.
/// On any problem, returns every error found and no packs.
pub fn load(root: &Path) -> Result<Vec<Pack>, Vec<FileError>> {
    let packs = load_all_packs(root)?;

    let mut errors = Vec::new();
    let order = validate(&packs, &mut errors);
    if !errors.is_empty() {
        return Err(errors);
    }

    // Each pack goes in a slot that can be emptied, so it can be moved out by position.
    let mut slots: Vec<Option<Pack>> = Vec::new();
    for pack in packs {
        slots.push(Some(pack));
    }

    let mut ordered = Vec::new();
    for index in order {
        if let Some(pack) = slots[index].take() {
            ordered.push(pack);
        }
    }

    Ok(ordered)
}
