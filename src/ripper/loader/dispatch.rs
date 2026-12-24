//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::content::RegistryDefs;
use crate::ripper::core::error::FileError;
use crate::ripper::core::file::read_text;
use crate::ripper::packs::pack::{Kind, Pack};

use super::kinds::entity::build::build_entity;
use super::kinds::event::build::build_event;
use super::kinds::sound::build::build_sound;
use super::kinds::terrain::build::build_terrain;
use super::kinds::action::build::build_action;

//-----------------------------------------------------
// Build all
//-----------------------------------------------------

/// Builds every data file of every pack, in the order given.
/// Problems are added to `errors`; a file with a problem is left out.
pub fn build_all(packs: &[Pack], errors: &mut Vec<FileError>) -> RegistryDefs {
    let mut built = RegistryDefs::default();

    for pack in packs {
        for file in &pack.data_files {
            // The id is the pack's name plus where the file sits in its pack
            let id = file.location.id(&pack.name);

            let text = match read_text(&file.path) {
                Ok(text) => text,
                Err(error) => {
                    errors.push(error);
                    continue;
                }
            };

            match file.location.kind {
                Kind::Terrain => {
                    if let Some(def) = build_terrain(&text, id, &file.path, errors) {
                        built.terrains.push(def);
                    }
                }
                Kind::Entity => {
                    if let Some(def) = build_entity(&text, id, &file.path, errors) {
                        built.entities.push(def);
                    }
                }
                Kind::Sound => {
                    if let Some(def) = build_sound(&text, id, &file.path, errors) {
                        built.sounds.push(def);
                    }
                }
                Kind::Event => {
                    if let Some(def) = build_event(&text, id, &file.path, errors) {
                        built.events.push(def);
                    }
                }
                Kind::Action => {
                    if let Some(def) = build_action(&text, id, &file.path, errors) {
                        built.actions.push(def);
                    }
                }
            }
        }
    }

    built
}
