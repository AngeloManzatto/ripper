//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::fs;
use std::path::{Path, PathBuf};

use crate::ripper::content::table::Named;
use crate::ripper::packs::pack::{DataFile, DataLocation, Kind, Pack, PackManifest};

use super::super::dispatch::build_all;
use super::fixture::{BEEP, CLICK, EMPTY, EVENT, GOBLIN, PLAYER, WALL, ACTION};

use crate::ripper::core::schema::ValueType;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn fresh_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn make_pack(root: &Path, name: &str, files: &[(Kind, &str, &str)]) -> Pack {
    let dir = root.join(name);
    fs::create_dir_all(&dir).unwrap();

    let mut data_files = Vec::new();
    for (kind, file_name, text) in files {
        let path = dir.join(format!("{file_name}.json"));
        fs::write(&path, text).unwrap();
        data_files.push(DataFile {
            path,
            location: DataLocation {
                kind: *kind,
                name: String::from(*file_name),
            },
        });
    }

    Pack {
        dir,
        name: String::from(name),
        manifest: PackManifest {
            format_version: None,
            version: String::from("0.1.0"),
            description: None,
            depends_on: Vec::new(),
        },
        data_files,
    }
}

//-----------------------------------------------------
// Build all
//-----------------------------------------------------

#[test]
fn terrain_files_are_built_with_the_id_of_their_pack_and_name() {
    let root = fresh_temp_dir("ripper_dispatch_ids");
    let packs = vec![make_pack(&root, "base", &[(Kind::Terrain, "wall", WALL)])];
    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert!(errors.is_empty());
    assert_eq!(built.terrains.len(), 1);
    assert_eq!(built.terrains[0].id, "base:wall");
}

#[test]
fn packs_and_files_are_built_in_the_order_given() {
    let root = fresh_temp_dir("ripper_dispatch_order");
    let packs = vec![
        make_pack(
            &root,
            "base",
            &[
                (Kind::Terrain, "empty", EMPTY),
                (Kind::Terrain, "wall", WALL),
            ],
        ),
        make_pack(&root, "ice", &[(Kind::Terrain, "snow", WALL)]),
    ];
    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    let ids: Vec<&str> = built.terrains.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, vec!["base:empty", "base:wall", "ice:snow"]);
}

#[test]
fn a_bad_file_is_reported_and_the_good_ones_are_still_built() {
    let root = fresh_temp_dir("ripper_dispatch_bad_file");
    let packs = vec![make_pack(
        &root,
        "base",
        &[
            (Kind::Terrain, "broken", "not json"),
            (Kind::Terrain, "wall", WALL),
        ],
    )];
    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert_eq!(errors.len(), 1);
    assert!(errors[0].path.ends_with("broken.json"));
    assert_eq!(built.terrains.len(), 1);
    assert_eq!(built.terrains[0].id, "base:wall");
}

#[test]
fn a_file_that_cannot_be_read_is_reported_and_the_rest_are_built() {
    let root = fresh_temp_dir("ripper_dispatch_unreadable");
    let packs = vec![make_pack(&root, "base", &[(Kind::Terrain, "wall", WALL)])];
    let mut packs = packs;
    packs[0].data_files.push(DataFile {
        path: root.join("base").join("ghost.json"),
        location: DataLocation {
            kind: Kind::Terrain,
            name: String::from("ghost"),
        },
    });
    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("cannot read"));
    assert_eq!(built.terrains.len(), 1);
}

#[test]
fn problems_in_several_files_are_all_reported() {
    let root = fresh_temp_dir("ripper_dispatch_many_errors");
    let packs = vec![make_pack(
        &root,
        "base",
        &[(Kind::Terrain, "a", "not json"), (Kind::Terrain, "b", "{}")],
    )];
    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert_eq!(errors.len(), 2);
    assert!(built.terrains.is_empty());
}

#[test]
fn entity_files_are_built_with_the_id_of_their_pack_and_name() {
    let root = fresh_temp_dir("ripper_dispatch_entity_ids");
    let packs = vec![make_pack(
        &root,
        "base",
        &[(Kind::Entity, "goblin", GOBLIN)],
    )];
    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert!(errors.is_empty());
    assert_eq!(built.entities.len(), 1);
    assert_eq!(built.entities[0].name(), "base:goblin");
}

#[test]
fn terrains_and_entities_of_one_pack_go_to_their_own_lists() {
    let root = fresh_temp_dir("ripper_dispatch_both_kinds");
    let packs = vec![make_pack(
        &root,
        "base",
        &[
            (Kind::Terrain, "wall", WALL),
            (Kind::Entity, "goblin", GOBLIN),
            (Kind::Entity, "player", PLAYER),
        ],
    )];
    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert!(errors.is_empty());
    assert_eq!(built.terrains.len(), 1);

    let names: Vec<&str> = built.entities.iter().map(|e| e.name()).collect();
    assert_eq!(names, vec!["base:goblin", "base:player"]);
}

#[test]
fn a_bad_entity_is_reported_and_the_good_files_are_still_built() {
    let root = fresh_temp_dir("ripper_dispatch_bad_entity");
    let packs = vec![make_pack(
        &root,
        "base",
        &[
            (Kind::Entity, "broken", "not json"),
            (Kind::Entity, "goblin", GOBLIN),
            (Kind::Terrain, "wall", WALL),
        ],
    )];
    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert_eq!(errors.len(), 1);
    assert!(errors[0].path.ends_with("broken.json"));
    assert_eq!(built.entities.len(), 1);
    assert_eq!(built.terrains.len(), 1);
}

#[test]
fn sound_files_are_built_with_the_id_of_their_pack_and_name() {
    let root = fresh_temp_dir("ripper_dispatch_sound_ids");
    let packs = vec![make_pack(&root, "base", &[(Kind::Sound, "beep", BEEP)])];
    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert!(errors.is_empty());
    assert_eq!(built.sounds.len(), 1);
    assert_eq!(built.sounds[0].name(), "base:beep");
}

#[test]
fn every_kind_of_one_pack_goes_to_its_own_list() {
    let root = fresh_temp_dir("ripper_dispatch_all_kinds");
    let packs = vec![make_pack(
        &root,
        "base",
        &[
            (Kind::Terrain, "wall", WALL),
            (Kind::Entity, "goblin", GOBLIN),
            (Kind::Sound, "beep", BEEP),
            (Kind::Sound, "click", CLICK),
            (Kind::Event, "activated", EVENT),
            (Kind::Action, "transfer", ACTION),
        ],
    )];
    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert!(errors.is_empty());
    assert_eq!(built.terrains.len(), 1);
    assert_eq!(built.entities.len(), 1);

    let names: Vec<&str> = built.sounds.iter().map(|s| s.name()).collect();
    assert_eq!(names, vec!["base:beep", "base:click"]);

    assert_eq!(built.events.len(), 1);
    assert_eq!(built.events[0].name(), "base:activated");

    assert_eq!(built.actions.len(), 1);
    assert_eq!(built.actions[0].name(), "base:transfer");

}

#[test]
fn a_bad_sound_is_reported_and_the_good_files_are_still_built() {
    let root = fresh_temp_dir("ripper_dispatch_bad_sound");
    let packs = vec![make_pack(
        &root,
        "base",
        &[
            (Kind::Sound, "broken", "not json"),
            (Kind::Sound, "beep", BEEP),
            (Kind::Terrain, "wall", WALL),
        ],
    )];
    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert_eq!(errors.len(), 1);
    assert!(errors[0].path.ends_with("broken.json"));
    assert_eq!(built.sounds.len(), 1);
    assert_eq!(built.terrains.len(), 1);
}

#[test]
fn a_sound_that_breaks_a_rule_is_reported_with_its_file() {
    let root = fresh_temp_dir("ripper_dispatch_sound_rule");
    let too_loud = r#"{"wave":"sine","frequency":440.0,"duration_ms":120,"volume":9.0}"#;
    let packs = vec![make_pack(&root, "base", &[(Kind::Sound, "loud", too_loud)])];
    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert_eq!(errors.len(), 1);
    assert!(errors[0].path.ends_with("loud.json"));
    assert!(errors[0].message.contains("volume"));
    assert!(built.sounds.is_empty());
}

//-----------------------------------------------------
// Event Dispatch
//-----------------------------------------------------

#[test]
fn event_files_are_built_with_the_id_of_their_pack_and_name() {
    let root = fresh_temp_dir("ripper_dispatch_event_ids");

    let packs = vec![make_pack(
        &root,
        "base",
        &[(Kind::Event, "activated", EVENT)],
    )];

    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert!(errors.is_empty());
    assert_eq!(built.events.len(), 1);

    let event = &built.events[0];

    assert_eq!(event.name(), "base:activated");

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
fn a_bad_event_is_reported_and_good_files_are_still_built() {
    let root = fresh_temp_dir("ripper_dispatch_bad_event");

    let invalid = r#"
    {
        "fields": [
            {"name": "actor", "type": "entity_id"},
            {"name": "actor", "type": "integer"}
        ]
    }
    "#;

    let packs = vec![make_pack(
        &root,
        "base",
        &[
            (Kind::Event, "broken", invalid),
            (Kind::Event, "activated", EVENT),
            (Kind::Terrain, "wall", WALL),
        ],
    )];

    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert_eq!(errors.len(), 1);
    assert!(errors[0].path.ends_with("broken.json"));
    assert!(errors[0].message.contains("duplicate schema field"));

    assert_eq!(built.events.len(), 1);
    assert_eq!(built.events[0].name(), "base:activated");
    assert_eq!(built.terrains.len(), 1);
}

//-----------------------------------------------------
// Action Dispatch
//-----------------------------------------------------

#[test]
fn action_files_are_built_with_the_id_of_their_pack_and_name() {
    let root = fresh_temp_dir("ripper_dispatch_action_ids");

    let packs = vec![make_pack(
        &root,
        "base",
        &[(Kind::Action, "transfer", ACTION)],
    )];

    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert!(errors.is_empty());
    assert_eq!(built.actions.len(), 1);

    let action = &built.actions[0];

    assert_eq!(action.name(), "base:transfer");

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
fn a_bad_action_is_reported_and_good_files_are_still_built() {
    let root = fresh_temp_dir("ripper_dispatch_bad_action");

    let invalid = r#"
    {
        "fields": [
            {"name": "target", "type": "entity_id"},
            {"name": "target", "type": "position"}
        ]
    }
    "#;

    let packs = vec![make_pack(
        &root,
        "base",
        &[
            (Kind::Action, "broken", invalid),
            (Kind::Action, "transfer", ACTION),
            (Kind::Event, "activated", EVENT),
            (Kind::Terrain, "wall", WALL),
        ],
    )];

    let mut errors = Vec::new();

    let built = build_all(&packs, &mut errors);

    assert_eq!(errors.len(), 1);
    assert!(errors[0].path.ends_with("broken.json"));

    assert!(
        errors[0].message.contains("duplicate schema field")
    );

    assert_eq!(built.actions.len(), 1);
    assert_eq!(built.actions[0].name(), "base:transfer");
    assert_eq!(built.events.len(), 1);
    assert_eq!(built.terrains.len(), 1);
}