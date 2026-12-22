//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::fs;
use std::path::PathBuf;

use super::super::load_registry::load_registry;
use super::fixture::{EMPTY, SNOW, WALL};

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::defs::terrain::TerrainDef;
use crate::ripper::content::ids::TerrainDefId;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

const BASE: &str = r#"{"version":"0.1.0"}"#;
const ICE: &str = r#"{"version":"0.1.0","depends_on":["base"]}"#;

fn fresh_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

// files: (kind folder, file name without .json, text)
fn write_pack(root: &PathBuf, folder: &str, pack_json: &str, files: &[(&str, &str, &str)]) {
    let dir = root.join(folder);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("pack.json"), pack_json).unwrap();
    for (kind, name, text) in files {
        fs::create_dir_all(dir.join(kind)).unwrap();
        fs::write(dir.join(kind).join(format!("{name}.json")), text).unwrap();
    }
}

//-----------------------------------------------------
// A good load
//-----------------------------------------------------

#[test]
fn packs_become_a_registry_with_every_terrain_findable_by_name() {
    let root = fresh_temp_dir("ripper_load_registry_ok");
    write_pack(
        &root,
        "base",
        BASE,
        &[("terrain", "wall", WALL), ("terrain", "empty", EMPTY)],
    );
    write_pack(&root, "ice", ICE, &[("terrain", "snow", SNOW)]);

    let registry = load_registry(&root).unwrap();

    assert_eq!(registry.table::<TerrainDef>().len(), 3);
    assert!(registry.id_of::<TerrainDef>("base:wall").is_some());
    assert!(registry.id_of::<TerrainDef>("base:empty").is_some());
    assert!(registry.id_of::<TerrainDef>("ice:snow").is_some());
}

#[test]
fn a_loaded_terrain_keeps_what_its_file_said() {
    let root = fresh_temp_dir("ripper_load_registry_keeps");
    write_pack(&root, "base", BASE, &[("terrain", "wall", WALL)]);

    let registry = load_registry(&root).unwrap();

    let id: TerrainDefId = registry.id_of("base:wall").unwrap();
    let wall = registry.get(id);
    assert_eq!(wall.glyph, Some('#'));
    assert!(!wall.walkable);
}

#[test]
fn a_terrain_from_a_later_pack_keeps_its_own_glyph() {
    let root = fresh_temp_dir("ripper_load_registry_later_pack");
    write_pack(&root, "base", BASE, &[("terrain", "wall", WALL)]);
    write_pack(&root, "ice", ICE, &[("terrain", "snow", SNOW)]);

    let registry = load_registry(&root).unwrap();

    let id: TerrainDefId = registry.id_of("ice:snow").unwrap();
    assert_eq!(registry.get(id).glyph, Some('*'));
}

#[test]
fn an_empty_root_gives_an_empty_registry() {
    let root = fresh_temp_dir("ripper_load_registry_empty");

    let registry = load_registry(&root).unwrap();

    assert!(registry.table::<TerrainDef>().is_empty());
    assert!(registry.table::<EntityDef>().is_empty());
}

//-----------------------------------------------------
// Each stage can stop the load
//-----------------------------------------------------

#[test]
fn a_missing_root_is_one_error() {
    let root = std::env::temp_dir().join("ripper_load_registry_missing_root");
    let _ = fs::remove_dir_all(&root);

    let errors = load_registry(&root).err().unwrap();

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, root);
}

#[test]
fn a_bad_pack_name_stops_the_load() {
    let root = fresh_temp_dir("ripper_load_registry_bad_pack");
    write_pack(&root, "Bad", BASE, &[("terrain", "wall", WALL)]);

    let errors = load_registry(&root).err().unwrap();

    assert_eq!(errors.len(), 1);
}

#[test]
fn a_bad_terrain_file_is_reported_with_its_path() {
    let root = fresh_temp_dir("ripper_load_registry_bad_file");
    write_pack(
        &root,
        "base",
        BASE,
        &[("terrain", "broken", "not json"), ("terrain", "wall", WALL)],
    );

    let errors = load_registry(&root).err().unwrap();

    assert_eq!(errors.len(), 1);
    assert!(errors[0].path.ends_with("broken.json"));
}

#[test]
fn the_same_glyph_in_two_packs_is_an_error_that_names_both_terrains() {
    let root = fresh_temp_dir("ripper_load_registry_same_glyph");
    write_pack(&root, "base", BASE, &[("terrain", "wall", WALL)]);
    write_pack(&root, "ice", ICE, &[("terrain", "rock", WALL)]);

    let errors = load_registry(&root).err().unwrap();

    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("base:wall"));
    assert!(errors[0].message.contains("ice:rock"));
}

#[test]
fn a_build_error_stops_the_load_before_the_rules_run() {
    let root = fresh_temp_dir("ripper_load_registry_stops_early");
    write_pack(
        &root,
        "base",
        BASE,
        &[
            ("terrain", "wall", WALL),
            ("terrain", "rock", WALL),
            ("terrain", "broken", "not json"),
        ],
    );

    let errors = load_registry(&root).err().unwrap();

    // only the broken file: the glyph clash is not reported until the file is fixed
    assert_eq!(errors.len(), 1);
}
