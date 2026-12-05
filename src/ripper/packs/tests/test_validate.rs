//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::{Path, PathBuf};

use super::super::pack::{DataLocation, Kind, Pack};
use super::super::validate::{
    load_order, validate, validate_dependencies_exist, validate_file, validate_location,
    validate_pack,
};

use super::fixture::{entity_file, pack, pack_with, terrain_file};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn at(name: &str) -> DataLocation {
    DataLocation {
        kind: Kind::Terrain,
        name: String::from(name),
    }
}

fn depending_on(mut p: Pack, names: &[&str]) -> Pack {
    let mut list = Vec::new();
    for name in names {
        list.push(String::from(*name));
    }
    p.manifest.depends_on = list;
    p
}

fn names_in_order(packs: &[Pack], order: &[usize]) -> Vec<String> {
    let mut names = Vec::new();
    for index in order {
        names.push(packs[*index].name.clone());
    }
    names
}

//-----------------------------------------------------
// Validate location
//-----------------------------------------------------

#[test]
fn a_plain_name_is_accepted() {
    let mut errors = Vec::new();
    validate_location(&at("wall"), Path::new("wall.json"), &mut errors);
    assert!(errors.is_empty());
}

#[test]
fn nested_names_are_accepted() {
    let mut errors = Vec::new();
    validate_location(&at("ground/rock"), Path::new("x.json"), &mut errors);
    assert!(errors.is_empty());
}

#[test]
fn a_bad_piece_is_one_error() {
    let mut errors = Vec::new();
    validate_location(&at("Wall"), Path::new("Wall.json"), &mut errors);
    assert_eq!(errors.len(), 1);
}

#[test]
fn every_bad_piece_is_reported_not_just_the_first() {
    let mut errors = Vec::new();
    validate_location(&at("Big/rock!"), Path::new("x.json"), &mut errors);
    assert_eq!(errors.len(), 2);
}

#[test]
fn a_good_piece_next_to_a_bad_one_adds_only_one_error() {
    let mut errors = Vec::new();
    validate_location(&at("ground/Rock"), Path::new("x.json"), &mut errors);
    assert_eq!(errors.len(), 1);
}

#[test]
fn an_empty_piece_is_an_error() {
    let mut errors = Vec::new();
    validate_location(&at("a//b"), Path::new("x.json"), &mut errors);
    assert_eq!(errors.len(), 1);
}

#[test]
fn errors_already_in_the_list_are_kept() {
    let mut errors = Vec::new();
    validate_location(&at("Bad"), Path::new("x.json"), &mut errors);
    validate_location(&at("good"), Path::new("y.json"), &mut errors);
    assert_eq!(errors.len(), 1);
}

//-----------------------------------------------------
// Validate file
//-----------------------------------------------------

#[test]
fn a_good_terrain_file_has_no_errors() {
    let mut errors = Vec::new();

    validate_file(
        &terrain_file("wall", "packs/base/terrain/wall.json"),
        &mut errors,
    );

    assert!(errors.is_empty());
}

#[test]
fn a_nested_entity_file_has_no_errors() {
    let mut errors = Vec::new();

    validate_file(
        &entity_file("enemies/goblin", "packs/base/entity/enemies/goblin.json"),
        &mut errors,
    );

    assert!(errors.is_empty());
}

#[test]
fn a_bad_file_name_is_an_error_that_names_the_file() {
    let mut errors = Vec::new();

    validate_file(
        &terrain_file("Wall", "packs/base/terrain/Wall.json"),
        &mut errors,
    );

    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].path,
        PathBuf::from("packs/base/terrain/Wall.json")
    );
}

//-----------------------------------------------------
// Validate pack
//-----------------------------------------------------

#[test]
fn a_good_pack_has_no_errors() {
    let mut errors = Vec::new();

    validate_pack(&pack("base"), &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn a_bad_pack_name_is_an_error_that_names_pack_json() {
    let mut errors = Vec::new();

    validate_pack(&pack("Base"), &mut errors);

    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].path,
        PathBuf::from("packs").join("Base").join("pack.json")
    );
}

#[test]
fn the_supported_format_version_and_none_are_fine() {
    let mut errors = Vec::new();
    let mut versioned = pack("base");
    versioned.manifest.format_version = Some(1);

    validate_pack(&versioned, &mut errors);
    validate_pack(&pack("base"), &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn another_format_version_is_an_error_that_shows_it() {
    let mut errors = Vec::new();
    let mut versioned = pack("base");
    versioned.manifest.format_version = Some(2);

    validate_pack(&versioned, &mut errors);

    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("format_version 2"));
}

#[test]
fn a_bad_name_and_a_bad_version_are_both_reported() {
    let mut errors = Vec::new();
    let mut broken = pack("Base");
    broken.manifest.format_version = Some(2);

    validate_pack(&broken, &mut errors);

    assert_eq!(errors.len(), 2);
}

//-----------------------------------------------------
// Validate dependencies exist
//-----------------------------------------------------

#[test]
fn dependencies_that_exist_are_fine() {
    let mut errors = Vec::new();
    let packs = vec![pack("base"), depending_on(pack("ice"), &["base"])];

    validate_dependencies_exist(&packs, &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn packs_without_dependencies_are_fine() {
    let mut errors = Vec::new();

    validate_dependencies_exist(&[pack("base")], &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn a_missing_dependency_is_an_error_that_names_both_packs() {
    let mut errors = Vec::new();
    let packs = vec![pack("base"), depending_on(pack("ice"), &["ghost"])];

    validate_dependencies_exist(&packs, &mut errors);

    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].path,
        PathBuf::from("packs").join("ice").join("pack.json")
    );
    assert!(errors[0].message.contains("`ice`"));
    assert!(errors[0].message.contains("`ghost`"));
}

#[test]
fn every_missing_dependency_is_reported() {
    let mut errors = Vec::new();
    let packs = vec![
        depending_on(pack("ice"), &["ghost", "base", "phantom"]),
        depending_on(pack("fire"), &["ghost"]),
    ];

    validate_dependencies_exist(&packs, &mut errors);

    assert_eq!(errors.len(), 4);
}

//-----------------------------------------------------
// Load order
//-----------------------------------------------------

#[test]
fn packs_without_dependencies_load_in_name_order() {
    let mut errors = Vec::new();
    let packs = vec![pack("b"), pack("a"), pack("c")];

    let order = load_order(&packs, &mut errors);

    assert!(errors.is_empty());
    assert_eq!(names_in_order(&packs, &order), vec!["a", "b", "c"]);
}

#[test]
fn a_pack_loads_after_what_it_depends_on() {
    let mut errors = Vec::new();
    let packs = vec![depending_on(pack("a"), &["z"]), pack("z")];

    let order = load_order(&packs, &mut errors);

    assert_eq!(names_in_order(&packs, &order), vec!["z", "a"]);
}

#[test]
fn a_chain_and_a_tie_are_ordered_by_dependency_then_name() {
    let mut errors = Vec::new();
    let packs = vec![
        depending_on(pack("ice"), &["base"]),
        depending_on(pack("fire"), &["base"]),
        pack("base"),
        depending_on(pack("steam"), &["fire", "ice"]),
    ];

    let order = load_order(&packs, &mut errors);

    assert!(errors.is_empty());
    assert_eq!(
        names_in_order(&packs, &order),
        vec!["base", "fire", "ice", "steam"]
    );
}

#[test]
fn two_packs_depending_on_each_other_are_both_reported() {
    let mut errors = Vec::new();
    let packs = vec![
        depending_on(pack("a"), &["b"]),
        depending_on(pack("b"), &["a"]),
    ];

    let order = load_order(&packs, &mut errors);

    assert!(order.is_empty());
    assert_eq!(errors.len(), 2);
}

#[test]
fn a_pack_depending_on_itself_is_reported() {
    let mut errors = Vec::new();
    let packs = vec![depending_on(pack("a"), &["a"])];

    load_order(&packs, &mut errors);

    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("`a`"));
}

#[test]
fn a_cycle_does_not_stop_the_other_packs_from_being_ordered() {
    let mut errors = Vec::new();
    let packs = vec![
        depending_on(pack("a"), &["b"]),
        depending_on(pack("b"), &["a"]),
        pack("x"),
    ];

    let order = load_order(&packs, &mut errors);

    assert_eq!(names_in_order(&packs, &order), vec!["x"]);
    assert_eq!(errors.len(), 2);
}

#[test]
fn a_pack_depending_on_a_cycle_is_reported_too() {
    let mut errors = Vec::new();
    let packs = vec![
        depending_on(pack("a"), &["b"]),
        depending_on(pack("b"), &["a"]),
        depending_on(pack("c"), &["a"]),
    ];

    load_order(&packs, &mut errors);

    assert_eq!(errors.len(), 3);
}

#[test]
fn an_unknown_dependency_is_left_to_the_other_rule() {
    let mut errors = Vec::new();
    let packs = vec![depending_on(pack("a"), &["ghost"])];

    let order = load_order(&packs, &mut errors);

    assert!(errors.is_empty());
    assert_eq!(order, vec![0]);
}

//-----------------------------------------------------
// Validate
//-----------------------------------------------------

#[test]
fn a_good_set_of_packs_passes_and_gets_an_order() {
    let mut errors = Vec::new();
    let packs = vec![
        depending_on(
            pack_with(
                "ice",
                vec![terrain_file("snow", "packs/ice/terrain/snow.json")],
            ),
            &["base"],
        ),
        pack_with(
            "base",
            vec![
                terrain_file("wall", "packs/base/terrain/wall.json"),
                terrain_file("empty", "packs/base/terrain/empty.json"),
                entity_file("enemies/goblin", "packs/base/entity/enemies/goblin.json"),
            ],
        ),
    ];

    let order = validate(&packs, &mut errors);

    assert!(errors.is_empty());
    assert_eq!(names_in_order(&packs, &order), vec!["base", "ice"]);
}

#[test]
fn problems_of_every_kind_are_reported_together() {
    let mut errors = Vec::new();
    let packs = vec![
        pack_with(
            "base",
            vec![terrain_file("wall", "packs/base/terrain/wall.json")],
        ),
        depending_on(
            pack_with(
                "ice-age",
                vec![terrain_file("Snow", "packs/ice-age/terrain/Snow.json")],
            ),
            &["ghost"],
        ),
    ];

    let order = validate(&packs, &mut errors);

    // a bad pack name, a bad file name, a missing dependency
    assert_eq!(errors.len(), 3);
    assert_eq!(order, vec![0, 1]);
}

#[test]
fn validate_runs_the_file_rule() {
    let mut errors = Vec::new();
    let packs = vec![pack_with(
        "base",
        vec![terrain_file("Wall", "packs/base/terrain/Wall.json")],
    )];

    validate(&packs, &mut errors);

    assert_eq!(errors.len(), 1);
}
