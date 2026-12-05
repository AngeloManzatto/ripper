//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::fs;
use std::path::PathBuf;

use super::fixture::BASE;

use super::super::pack::Kind;
use super::super::read::{
    collect_files, find_files, load_all_packs, load_pack, read_pack, sorted_entries,
};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

// The content of a data file is never read by this module, so any text will do.
const ANY: &str = "{}";

fn fresh_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_temp(name: &str, content: &str) -> PathBuf {
    let path = std::env::temp_dir().join(name);
    fs::write(&path, content).unwrap();
    path
}

fn write_pack(root: &PathBuf, folder: &str, pack_json: &str, files: &[(&str, &str)]) {
    let dir = root.join(folder);
    fs::create_dir_all(dir.join("terrain")).unwrap();
    fs::write(dir.join("pack.json"), pack_json).unwrap();
    for (file, content) in files {
        fs::write(dir.join("terrain").join(file), content).unwrap();
    }
}

//-----------------------------------------------------
// Sorted entries
//-----------------------------------------------------

#[test]
fn entries_come_back_sorted_by_name() {
    let dir = fresh_temp_dir("ripper_sorted_entries");
    fs::write(dir.join("c.json"), "").unwrap();
    fs::write(dir.join("a.json"), "").unwrap();
    fs::write(dir.join("b.json"), "").unwrap();

    let paths = sorted_entries(&dir).unwrap();

    assert_eq!(
        paths,
        vec![dir.join("a.json"), dir.join("b.json"), dir.join("c.json")]
    );
}

#[test]
fn a_missing_folder_is_an_error_that_names_the_folder() {
    let dir = std::env::temp_dir().join("ripper_folder_that_does_not_exist");
    let _ = fs::remove_dir_all(&dir);

    let error = sorted_entries(&dir).unwrap_err();

    assert_eq!(error.path, dir);
    assert!(error.message.contains("cannot read the folder"));
}

//-----------------------------------------------------
// Read pack
//-----------------------------------------------------

#[test]
fn a_valid_pack_file_is_read() {
    let path = write_temp("ripper_read_pack_valid.json", BASE);

    let manifest = read_pack(&path).unwrap();

    assert_eq!(manifest.version, "0.1.0");
    assert!(manifest.depends_on.is_empty());
}

#[test]
fn a_pack_file_without_a_version_is_an_error() {
    let path = write_temp("ripper_read_pack_no_version.json", r#"{"description":"x"}"#);

    let error = read_pack(&path).unwrap_err();

    assert!(error.message.contains("version"));
}

#[test]
fn a_pack_file_that_is_not_json_is_an_error() {
    let path = write_temp("ripper_read_pack_not_json.json", "this is not json");

    let error = read_pack(&path).unwrap_err();

    assert!(error.message.contains("invalid definition"));
}

#[test]
fn a_missing_pack_file_is_an_error_that_names_the_file() {
    let path = std::env::temp_dir().join("ripper_read_pack_does_not_exist.json");
    let _ = fs::remove_file(&path);

    let error = read_pack(&path).unwrap_err();

    assert_eq!(error.path, path);
    assert!(error.message.contains("cannot read"));
}

//-----------------------------------------------------
// Collect files
//-----------------------------------------------------

#[test]
fn every_file_is_found_in_subfolders_in_a_fixed_order() {
    let dir = fresh_temp_dir("ripper_collect_files");
    fs::create_dir_all(dir.join("terrain").join("sub")).unwrap();
    fs::write(dir.join("pack.json"), "{}").unwrap();
    fs::write(dir.join("notes.txt"), "").unwrap();
    fs::write(dir.join("terrain").join("wall.json"), "{}").unwrap();
    fs::write(dir.join("terrain").join("empty.json"), "{}").unwrap();
    fs::write(dir.join("terrain").join("sub").join("deep.json"), "{}").unwrap();
    let mut found = Vec::new();
    let mut errors = Vec::new();

    collect_files(&dir, &mut found, &mut errors);

    assert!(errors.is_empty());
    assert_eq!(
        found,
        vec![
            dir.join("notes.txt"),
            dir.join("pack.json"),
            dir.join("terrain").join("empty.json"),
            dir.join("terrain").join("sub").join("deep.json"),
            dir.join("terrain").join("wall.json"),
        ]
    );
}

#[test]
fn a_folder_that_cannot_be_read_is_reported_not_hidden() {
    let dir = std::env::temp_dir().join("ripper_collect_missing");
    let _ = fs::remove_dir_all(&dir);
    let mut found = Vec::new();
    let mut errors = Vec::new();

    collect_files(&dir, &mut found, &mut errors);

    assert!(found.is_empty());
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, dir);
}

//-----------------------------------------------------
// Find files
//-----------------------------------------------------

#[test]
fn find_files_returns_the_files_in_a_fixed_order() {
    let dir = fresh_temp_dir("ripper_find_files");
    fs::create_dir_all(dir.join("terrain")).unwrap();
    fs::write(dir.join("pack.json"), "{}").unwrap();
    fs::write(dir.join("notes.txt"), "").unwrap();
    fs::write(dir.join("terrain").join("wall.json"), "{}").unwrap();
    fs::write(dir.join("terrain").join("empty.json"), "{}").unwrap();

    let found = find_files(&dir).unwrap();

    assert_eq!(
        found,
        vec![
            dir.join("notes.txt"),
            dir.join("pack.json"),
            dir.join("terrain").join("empty.json"),
            dir.join("terrain").join("wall.json"),
        ]
    );
}

#[test]
fn find_files_in_an_empty_folder_gives_an_empty_list() {
    let dir = fresh_temp_dir("ripper_find_files_empty");

    let found = find_files(&dir).unwrap();

    assert!(found.is_empty());
}

#[test]
fn find_files_reports_a_missing_folder() {
    let dir = std::env::temp_dir().join("ripper_find_files_missing");
    let _ = fs::remove_dir_all(&dir);

    let errors = find_files(&dir).unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, dir);
}

//-----------------------------------------------------
// Load pack
//-----------------------------------------------------

#[test]
fn a_pack_folder_is_loaded_with_its_files() {
    let dir = fresh_temp_dir("ripper_load_pack_ok");
    fs::create_dir_all(dir.join("terrain")).unwrap();
    fs::write(dir.join("pack.json"), BASE).unwrap();
    fs::write(dir.join("terrain").join("wall.json"), ANY).unwrap();
    fs::write(dir.join("terrain").join("empty.json"), ANY).unwrap();

    let pack = load_pack(&dir).unwrap();

    assert_eq!(pack.manifest.version, "0.1.0");
    assert_eq!(pack.data_files.len(), 2);

    assert_eq!(
        pack.data_files[0].path,
        dir.join("terrain").join("empty.json")
    );
    assert_eq!(pack.data_files[0].location.kind, Kind::Terrain);
    assert_eq!(pack.data_files[0].location.name, "empty");

    assert_eq!(pack.data_files[1].location.name, "wall");
}

#[test]
fn the_pack_name_is_the_folder_name() {
    let dir = fresh_temp_dir("ripper_load_pack_name");
    fs::write(dir.join("pack.json"), BASE).unwrap();

    let pack = load_pack(&dir).unwrap();

    assert_eq!(pack.name, "ripper_load_pack_name");
    assert_eq!(pack.dir, dir);
}

#[test]
fn nested_folders_become_part_of_the_location_name() {
    let dir = fresh_temp_dir("ripper_load_pack_nested");
    fs::create_dir_all(dir.join("terrain").join("ground")).unwrap();
    fs::write(dir.join("pack.json"), BASE).unwrap();
    fs::write(dir.join("terrain").join("ground").join("rock.json"), ANY).unwrap();

    let pack = load_pack(&dir).unwrap();

    assert_eq!(pack.data_files[0].location.name, "ground/rock");
}

#[test]
fn an_entity_file_gets_the_entity_kind() {
    let dir = fresh_temp_dir("ripper_load_pack_entity");
    fs::create_dir_all(dir.join("entity").join("enemies")).unwrap();
    fs::write(dir.join("pack.json"), BASE).unwrap();
    fs::write(dir.join("entity").join("enemies").join("goblin.json"), ANY).unwrap();

    let pack = load_pack(&dir).unwrap();

    assert_eq!(pack.data_files.len(), 1);
    assert_eq!(pack.data_files[0].location.kind, Kind::Entity);
    assert_eq!(pack.data_files[0].location.name, "enemies/goblin");
}

#[test]
fn a_file_with_broken_content_is_not_opened_here() {
    let dir = fresh_temp_dir("ripper_load_pack_broken_content");
    fs::create_dir_all(dir.join("terrain")).unwrap();
    fs::write(dir.join("pack.json"), BASE).unwrap();
    fs::write(dir.join("terrain").join("broken.json"), "not json").unwrap();

    let pack = load_pack(&dir).unwrap();

    assert_eq!(pack.data_files.len(), 1);
}

#[test]
fn a_pack_folder_without_pack_json_is_an_error() {
    let dir = fresh_temp_dir("ripper_load_pack_no_manifest");

    let errors = load_pack(&dir).unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, dir);
    assert!(errors[0].message.contains("pack.json"));
}

#[test]
fn a_json_file_at_the_pack_root_is_an_error_that_names_the_file() {
    let dir = fresh_temp_dir("ripper_load_pack_root_file");
    fs::write(dir.join("pack.json"), BASE).unwrap();
    fs::write(dir.join("notes.json"), ANY).unwrap();

    let errors = load_pack(&dir).unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, dir.join("notes.json"));
    assert!(errors[0].message.contains("pack root"));
}

#[test]
fn an_unknown_kind_folder_is_an_error_that_names_the_file() {
    let dir = fresh_temp_dir("ripper_load_pack_unknown_kind");
    fs::create_dir_all(dir.join("banana")).unwrap();
    fs::write(dir.join("pack.json"), BASE).unwrap();
    fs::write(dir.join("banana").join("x.json"), ANY).unwrap();

    let errors = load_pack(&dir).unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, dir.join("banana").join("x.json"));
    assert!(errors[0].message.contains("unknown kind"));
}

#[test]
fn a_file_that_is_not_json_is_an_error_that_names_the_file() {
    let dir = fresh_temp_dir("ripper_load_pack_not_json_file");
    fs::create_dir_all(dir.join("terrain")).unwrap();
    fs::write(dir.join("pack.json"), BASE).unwrap();
    fs::write(dir.join("terrain").join("readme.txt"), "hello").unwrap();

    let errors = load_pack(&dir).unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, dir.join("terrain").join("readme.txt"));
    assert!(errors[0].message.contains("not a .json file"));
}

#[test]
fn every_misplaced_file_is_reported_not_just_the_first() {
    let dir = fresh_temp_dir("ripper_load_pack_many_errors");
    fs::create_dir_all(dir.join("terrain")).unwrap();
    fs::create_dir_all(dir.join("banana")).unwrap();
    fs::write(dir.join("pack.json"), "not json").unwrap();
    fs::write(dir.join("notes.json"), ANY).unwrap();
    fs::write(dir.join("banana").join("x.json"), ANY).unwrap();
    fs::write(dir.join("terrain").join("readme.txt"), "hello").unwrap();
    fs::write(dir.join("terrain").join("ok.json"), ANY).unwrap();

    let errors = load_pack(&dir).unwrap_err();

    // the pack file, a root file, an unknown kind folder, a non-json file
    assert_eq!(errors.len(), 4);
}

//-----------------------------------------------------
// Load all packs
//-----------------------------------------------------

#[test]
fn every_pack_folder_in_the_root_is_loaded_in_folder_order() {
    let root = fresh_temp_dir("ripper_load_all_ok");
    write_pack(&root, "ice", BASE, &[]);
    write_pack(&root, "base", BASE, &[("wall.json", ANY)]);
    fs::write(root.join("README.txt"), "not a pack").unwrap();

    let packs = load_all_packs(&root).unwrap();

    assert_eq!(packs.len(), 2);
    assert_eq!(packs[0].name, "base");
    assert_eq!(packs[0].data_files.len(), 1);
    assert_eq!(packs[1].name, "ice");
}

#[test]
fn an_empty_root_gives_no_packs() {
    let root = fresh_temp_dir("ripper_load_all_empty");

    let packs = load_all_packs(&root).unwrap();

    assert!(packs.is_empty());
}

#[test]
fn a_missing_root_is_one_error() {
    let root = std::env::temp_dir().join("ripper_load_all_missing");
    let _ = fs::remove_dir_all(&root);

    let errors = load_all_packs(&root).unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, root);
}

#[test]
fn broken_packs_are_all_reported_and_no_packs_are_returned() {
    let root = fresh_temp_dir("ripper_load_all_broken");
    write_pack(&root, "base", BASE, &[("wall.json", ANY)]);
    write_pack(&root, "ice", "not json", &[]);
    write_pack(&root, "fire", BASE, &[]);
    fs::write(root.join("fire").join("notes.json"), "{}").unwrap();

    let errors = load_all_packs(&root).unwrap_err();

    assert_eq!(errors.len(), 2);
}
