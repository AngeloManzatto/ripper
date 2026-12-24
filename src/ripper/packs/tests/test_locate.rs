//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashSet;
use std::path::Path;

use super::super::locate::locate_file_data;
use super::super::{DataLocation, Kind};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn a_terrain_file_gives_its_kind_and_name() {
    let found = locate_file_data(Path::new("terrain/wall.json")).unwrap();
    assert_eq!(
        found,
        DataLocation {
            kind: Kind::Terrain,
            name: String::from("wall")
        }
    );
}

#[test]
fn nested_folders_become_part_of_the_name() {
    let found = locate_file_data(Path::new("terrain/ground/rock.json")).unwrap();
    assert_eq!(found.kind, Kind::Terrain);
    assert_eq!(found.name, "ground/rock");
}

#[test]
fn deep_nesting_is_allowed() {
    let found = locate_file_data(Path::new("terrain/a/b/c/d.json")).unwrap();
    assert_eq!(found.name, "a/b/c/d");
}

#[test]
fn a_file_at_the_pack_root_is_an_error() {
    let error = locate_file_data(Path::new("notes.json")).unwrap_err();
    assert!(error.contains("pack root"), "got: {error}");
}

#[test]
fn an_unknown_kind_folder_is_an_error() {
    let error = locate_file_data(Path::new("banana/x.json")).unwrap_err();
    assert!(error.contains("unknown kind"), "got: {error}");
}

#[test]
fn a_file_that_is_not_json_is_an_error() {
    let error = locate_file_data(Path::new("terrain/wall.txt")).unwrap_err();
    assert!(error.contains("json"), "got: {error}");
}

#[test]
fn a_file_with_no_extension_is_an_error() {
    let error = locate_file_data(Path::new("terrain/wall")).unwrap_err();
    assert!(error.contains("json"), "got: {error}");
}

#[test]
fn a_kind_folder_alone_is_an_error() {
    let error = locate_file_data(Path::new("terrain")).unwrap_err();
    assert!(error.contains("pack root"), "got: {error}");
}

#[test]
fn a_file_with_no_name_is_an_error() {
    let error = locate_file_data(Path::new("terrain/.json")).unwrap_err();
    assert!(error.contains("no name"), "got: {error}");
}

#[test]
fn the_id_is_pack_colon_name() {
    let location = DataLocation {
        kind: Kind::Terrain,
        name: String::from("wall"),
    };
    assert_eq!(location.id("base"), "base:wall");
}

#[test]
fn the_id_keeps_nested_folders() {
    let location = DataLocation {
        kind: Kind::Terrain,
        name: String::from("ground/rock"),
    };
    assert_eq!(location.id("base"), "base:ground/rock");
}

#[test]
fn an_entity_file_gives_the_entity_kind() {
    let found = locate_file_data(Path::new("entity/enemies/goblin.json")).unwrap();
    assert_eq!(
        found,
        DataLocation {
            kind: Kind::Entity,
            name: String::from("enemies/goblin")
        }
    );
}

#[test]
fn each_kind_has_its_folder_name() {
    assert_eq!(Kind::Terrain.folder(), "terrain");
    assert_eq!(Kind::Entity.folder(), "entity");
}

#[test]
fn a_folder_name_gives_its_kind() {
    assert_eq!(Kind::from_folder("terrain"), Some(Kind::Terrain));
    assert_eq!(Kind::from_folder("entity"), Some(Kind::Entity));
}

#[test]
fn an_unknown_folder_name_gives_no_kind() {
    assert_eq!(Kind::from_folder("banana"), None);
    assert_eq!(Kind::from_folder(""), None);
    assert_eq!(Kind::from_folder("Terrain"), None);
}

#[test]
fn every_kind_round_trips_through_its_folder_name() {
    for kind in Kind::ALL {
        assert_eq!(Kind::from_folder(kind.folder()), Some(kind));
    }
}

#[test]
fn no_two_kinds_share_a_folder_name() {
    let mut folders = HashSet::new();
    for kind in Kind::ALL {
        folders.insert(kind.folder());
    }
    assert_eq!(folders.len(), Kind::ALL.len());
}

#[test]
fn event_files_are_located_correctly() {
    use crate::ripper::packs::locate::locate_file_data;
    use crate::ripper::packs::pack::Kind;
    use std::path::Path;

    let location = locate_file_data(Path::new("event/mechanisms/activated.json")).unwrap();

    assert_eq!(location.kind, Kind::Event);
    assert_eq!(location.name, "mechanisms/activated");

    assert_eq!(location.id("base"), "base:mechanisms/activated");
}

#[test]
fn action_files_are_located_correctly() {
    use crate::ripper::packs::locate::locate_file_data;
    use crate::ripper::packs::pack::Kind;
    use std::path::Path;

    let location = locate_file_data(
        Path::new("action/mechanisms/transfer.json")
    ).unwrap();

    assert_eq!(location.kind, Kind::Action);
    assert_eq!(location.name, "mechanisms/transfer");

    assert_eq!(
        location.id("base"),
        "base:mechanisms/transfer"
    );
}