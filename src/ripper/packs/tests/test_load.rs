//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::fs;
use std::path::PathBuf;

use super::super::load::load;
use super::fixture::BASE;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn fresh_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_pack(root: &PathBuf, folder: &str, pack_json: &str) {
    let dir = root.join(folder);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("pack.json"), pack_json).unwrap();
}

//-----------------------------------------------------
// Load
//-----------------------------------------------------

#[test]
fn packs_come_back_in_load_order_not_folder_order() {
    let root = fresh_temp_dir("ripper_load_order");
    write_pack(&root, "a", r#"{"version":"0.1.0","depends_on":["z"]}"#);
    write_pack(&root, "z", BASE);

    let packs = load(&root).unwrap();

    assert_eq!(packs.len(), 2);
    assert_eq!(packs[0].name, "z");
    assert_eq!(packs[1].name, "a");
}

#[test]
fn packs_without_dependencies_come_back_in_name_order() {
    let root = fresh_temp_dir("ripper_load_name_order");
    write_pack(&root, "c", BASE);
    write_pack(&root, "a", BASE);
    write_pack(&root, "b", BASE);

    let packs = load(&root).unwrap();

    assert_eq!(packs[0].name, "a");
    assert_eq!(packs[1].name, "b");
    assert_eq!(packs[2].name, "c");
}

#[test]
fn an_empty_root_gives_no_packs() {
    let root = fresh_temp_dir("ripper_load_empty");

    let packs = load(&root).unwrap();

    assert!(packs.is_empty());
}

#[test]
fn a_reading_error_is_returned() {
    let root = std::env::temp_dir().join("ripper_load_missing_root");
    let _ = fs::remove_dir_all(&root);

    let errors = load(&root).unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, root);
}

#[test]
fn a_validation_error_is_returned() {
    let root = fresh_temp_dir("ripper_load_bad_name");
    write_pack(&root, "Bad", BASE);

    let errors = load(&root).unwrap_err();

    assert_eq!(errors.len(), 1);
}

#[test]
fn a_missing_dependency_is_returned() {
    let root = fresh_temp_dir("ripper_load_missing_dependency");
    write_pack(
        &root,
        "ice",
        r#"{"version":"0.1.0","depends_on":["ghost"]}"#,
    );

    let errors = load(&root).unwrap_err();

    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("`ghost`"));
}

#[test]
fn every_validation_error_is_reported_together() {
    let root = fresh_temp_dir("ripper_load_many_errors");
    write_pack(&root, "Bad", BASE);
    write_pack(
        &root,
        "ice",
        r#"{"version":"0.1.0","depends_on":["ghost"]}"#,
    );

    let errors = load(&root).unwrap_err();

    assert_eq!(errors.len(), 2);
}
