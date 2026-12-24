//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::fs;
use std::path::PathBuf;

use super::super::load_registry::load_registry;
use super::fixture::{BEEP, EMPTY, EVENT, GOBLIN, SNOW, WALL, ACTION};

use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::defs::terrain::TerrainDef;
use crate::ripper::content::ids::TerrainDefId;

use crate::ripper::content::defs::event::EventDef;
use crate::ripper::content::defs::sound::SoundDef;
use crate::ripper::content::ids::EventDefId;
use crate::ripper::core::schema::ValueType;
use crate::ripper::content::defs::action::ActionDef;
use crate::ripper::content::ids::ActionDefId;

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
    assert!(registry.table::<SoundDef>().is_empty());
    assert!(registry.table::<EventDef>().is_empty());
    assert!(registry.table::<ActionDef>().is_empty());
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

//-----------------------------------------------------
// Event Loading
//-----------------------------------------------------

#[test]
fn a_loaded_event_preserves_its_payload_schema() {
    let root = fresh_temp_dir("ripper_load_event_schema");

    write_pack(&root, "base", BASE, &[("event", "activated", EVENT)]);

    let registry = load_registry(&root).unwrap();

    assert_eq!(registry.table::<EventDef>().len(), 1);

    let id: EventDefId = registry.id_of("base:activated").unwrap();

    let event = registry.get(id);

    assert_eq!(event.schema().len(), 2);

    assert_eq!(
        event.schema().field_type("actor"),
        Some(&ValueType::EntityId)
    );

    assert_eq!(
        event.schema().field_type("active"),
        Some(&ValueType::Boolean)
    );
}

#[test]
fn nested_events_from_different_packs_have_distinct_ids() {
    let root = fresh_temp_dir("ripper_load_nested_events");

    write_pack(
        &root,
        "base",
        BASE,
        &[("event/mechanisms", "activated", EVENT)],
    );

    write_pack(
        &root,
        "ice",
        ICE,
        &[("event/mechanisms", "activated", EVENT)],
    );

    let registry = load_registry(&root).unwrap();

    assert_eq!(registry.table::<EventDef>().len(), 2);

    let base_id: EventDefId = registry.id_of("base:mechanisms/activated").unwrap();

    let ice_id: EventDefId = registry.id_of("ice:mechanisms/activated").unwrap();

    assert_ne!(base_id, ice_id);
}

#[test]
fn all_content_kinds_coexist_in_registry() {
    let root = fresh_temp_dir("ripper_load_all_content_kinds");

    write_pack(
        &root,
        "base",
        BASE,
        &[
            ("terrain", "wall", WALL),
            ("entity", "goblin", GOBLIN),
            ("sound", "beep", BEEP),
            ("event", "activated", EVENT),
            ("action", "transfer", ACTION),
        ],
    );

    let registry = load_registry(&root).unwrap();

    assert_eq!(registry.table::<TerrainDef>().len(), 1);
    assert_eq!(registry.table::<EntityDef>().len(), 1);
    assert_eq!(registry.table::<SoundDef>().len(), 1);
    assert_eq!(registry.table::<EventDef>().len(), 1);

    assert!(registry.id_of::<TerrainDef>("base:wall").is_some());

    assert!(registry.id_of::<EntityDef>("base:goblin").is_some());

    assert!(registry.id_of::<SoundDef>("base:beep").is_some());

    assert!(registry.id_of::<EventDef>("base:activated").is_some());

    assert_eq!(registry.table::<ActionDef>().len(), 1);

    assert!(
        registry.id_of::<ActionDef>("base:transfer").is_some()
    );

}

//-----------------------------------------------------
// Event Loading Errors
//-----------------------------------------------------

#[test]
fn an_invalid_event_prevents_registry_creation() {
    let root = fresh_temp_dir("ripper_load_invalid_event");

    let invalid = r#"
    {
        "fields": [
            {"name": "actor", "type": "entity_id"},
            {"name": "actor", "type": "integer"}
        ]
    }
    "#;

    write_pack(
        &root,
        "base",
        BASE,
        &[
            ("event", "activated", EVENT),
            ("event", "broken", invalid),
            ("terrain", "wall", WALL),
        ],
    );

    let errors = load_registry(&root).err().unwrap();

    assert_eq!(errors.len(), 1);

    assert!(errors[0].path.ends_with("broken.json"));

    assert!(errors[0].message.contains("duplicate schema field"));
}

#[test]
fn errors_from_multiple_invalid_events_are_accumulated() {
    let root = fresh_temp_dir("ripper_load_event_errors");

    let invalid_name = r#"
    {
        "fields": [
            {"name": "invalid name", "type": "boolean"}
        ]
    }
    "#;

    let invalid_type = r#"
    {
        "fields": [
            {"name": "actor", "type": "unknown"}
        ]
    }
    "#;

    write_pack(
        &root,
        "base",
        BASE,
        &[
            ("event", "bad_name", invalid_name),
            ("event", "bad_type", invalid_type),
            ("event", "activated", EVENT),
        ],
    );

    let errors = load_registry(&root).err().unwrap();

    assert_eq!(errors.len(), 2);

    assert!(
        errors
            .iter()
            .any(|error| error.path.ends_with("bad_name.json"))
    );

    assert!(
        errors
            .iter()
            .any(|error| error.path.ends_with("bad_type.json"))
    );
}

//-----------------------------------------------------
// Action Loading
//-----------------------------------------------------

#[test]
fn a_loaded_action_preserves_its_parameter_schema() {
    let root = fresh_temp_dir("ripper_load_action_schema");

    write_pack(
        &root,
        "base",
        BASE,
        &[("action", "transfer", ACTION)],
    );

    let registry = load_registry(&root).unwrap();

    assert_eq!(registry.table::<ActionDef>().len(), 1);

    let id: ActionDefId = registry
        .id_of("base:transfer")
        .unwrap();

    let action = registry.get(id);

    assert_eq!(action.schema().len(), 2);

    assert_eq!(
        action.schema().field_type("target"),
        Some(&ValueType::EntityId)
    );

    assert_eq!(
        action.schema().field_type("amount"),
        Some(&ValueType::Integer)
    );
}

#[test]
fn nested_actions_from_different_packs_have_distinct_ids() {
    let root = fresh_temp_dir("ripper_load_nested_actions");

    write_pack(
        &root,
        "base",
        BASE,
        &[("action/mechanisms", "transfer", ACTION)],
    );

    write_pack(
        &root,
        "ice",
        ICE,
        &[("action/mechanisms", "transfer", ACTION)],
    );

    let registry = load_registry(&root).unwrap();

    assert_eq!(registry.table::<ActionDef>().len(), 2);

    let base_id: ActionDefId = registry
        .id_of("base:mechanisms/transfer")
        .unwrap();

    let ice_id: ActionDefId = registry
        .id_of("ice:mechanisms/transfer")
        .unwrap();

    assert_ne!(base_id, ice_id);
}

//-----------------------------------------------------
// Action Loading Errors
//-----------------------------------------------------

#[test]
fn an_invalid_action_prevents_registry_creation() {
    let root = fresh_temp_dir("ripper_load_invalid_action");

    let invalid = r#"
    {
        "fields": [
            {"name": "target", "type": "entity_id"},
            {"name": "target", "type": "position"}
        ]
    }
    "#;

    write_pack(
        &root,
        "base",
        BASE,
        &[
            ("action", "transfer", ACTION),
            ("action", "broken", invalid),
            ("event", "activated", EVENT),
        ],
    );

    let errors = load_registry(&root).err().unwrap();

    assert_eq!(errors.len(), 1);

    assert!(errors[0].path.ends_with("broken.json"));

    assert!(
        errors[0].message.contains("duplicate schema field")
    );
}

#[test]
fn errors_from_multiple_invalid_actions_are_accumulated() {
    let root = fresh_temp_dir("ripper_load_action_errors");

    let invalid_name = r#"
    {
        "fields": [
            {"name": "invalid name", "type": "boolean"}
        ]
    }
    "#;

    let invalid_type = r#"
    {
        "fields": [
            {"name": "target", "type": "unknown"}
        ]
    }
    "#;

    write_pack(
        &root,
        "base",
        BASE,
        &[
            ("action", "bad_name", invalid_name),
            ("action", "bad_type", invalid_type),
            ("action", "transfer", ACTION),
        ],
    );

    let errors = load_registry(&root).err().unwrap();

    assert_eq!(errors.len(), 2);

    assert!(
        errors.iter().any(|error|
            error.path.ends_with("bad_name.json")
        )
    );

    assert!(
        errors.iter().any(|error|
            error.path.ends_with("bad_type.json")
        )
    );
}