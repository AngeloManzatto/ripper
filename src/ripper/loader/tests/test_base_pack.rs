//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::PathBuf;

use crate::ripper::content::Registry;
use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::defs::terrain::TerrainDef;
use crate::ripper::content::ids::TerrainDefId;

use crate::ripper::content::defs::sound::{SoundDef, Wave};
use crate::ripper::content::ids::SoundDefId;

use super::super::load_registry::load_registry;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

// The real `assets/packs` folder of the project, not a temporary one.
fn packs_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("packs")
}

fn base_with_sounds() -> Registry {
    load_registry(&packs_root()).expect("the base pack loads")
}

//-----------------------------------------------------
// The base pack
//-----------------------------------------------------

#[test]
fn the_base_pack_loads_both_kinds() {
    let registry = load_registry(&packs_root()).unwrap();

    assert_eq!(registry.table::<TerrainDef>().len(), 2);
    assert_eq!(registry.table::<EntityDef>().len(), 2);
}

#[test]
fn the_base_terrains_take_their_positions_in_file_order() {
    let registry = load_registry(&packs_root()).unwrap();

    assert_eq!(
        registry.id_of::<TerrainDef>("base:empty"),
        Some(TerrainDefId::new(0))
    );
    assert_eq!(
        registry.id_of::<TerrainDef>("base:wall"),
        Some(TerrainDefId::new(1))
    );
}

#[test]
fn the_base_terrains_keep_what_their_files_say() {
    let registry = load_registry(&packs_root()).unwrap();

    let wall_id = registry.id_of::<TerrainDef>("base:wall").unwrap();
    let wall = registry.get(wall_id);

    assert_eq!(wall.glyph, Some('#'));
    assert!(!wall.walkable);
    assert!(!wall.transparent);
}

#[test]
fn the_base_entities_are_found_by_name_with_their_sizes() {
    let registry = load_registry(&packs_root()).unwrap();

    let goblin = registry.get(registry.id_of::<EntityDef>("base:goblin").unwrap());
    let player = registry.get(registry.id_of::<EntityDef>("base:player").unwrap());

    assert_eq!(goblin.sprite().width(), 1);
    assert_eq!(goblin.sprite().height(), 1);
    assert_eq!(player.sprite().width(), 2);
    assert_eq!(player.sprite().height(), 2);
}

#[test]
fn the_base_pack_loads_its_sounds_in_file_order() {
    let registry = base_with_sounds();

    assert_eq!(registry.table::<SoundDef>().len(), 2);
    assert_eq!(
        registry.id_of::<SoundDef>("base:beep"),
        Some(SoundDefId::new(0))
    );
    assert_eq!(
        registry.id_of::<SoundDef>("base:click"),
        Some(SoundDefId::new(1))
    );
}

#[test]
fn the_base_sounds_keep_their_data() {
    let registry = base_with_sounds();

    let beep = registry.get(registry.id_of::<SoundDef>("base:beep").unwrap());
    assert_eq!(beep.wave, Wave::Square);
    assert_eq!(beep.frequency, 440.0);
    assert_eq!(beep.duration_ms, 120);
    assert_eq!(beep.volume, 0.5);

    let click = registry.get(registry.id_of::<SoundDef>("base:click").unwrap());
    assert_eq!(click.wave, Wave::Triangle);
    assert_eq!(click.frequency, 880.0);
    assert_eq!(click.duration_ms, 30);
    assert_eq!(click.volume, 0.3);
}

#[test]
fn adding_sounds_does_not_disturb_the_other_kinds() {
    let registry = base_with_sounds();

    assert_eq!(registry.table::<TerrainDef>().len(), 2);
    assert_eq!(registry.table::<EntityDef>().len(), 2);
}
