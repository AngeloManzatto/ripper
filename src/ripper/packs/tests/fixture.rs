//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::PathBuf;

use super::super::pack::{DataFile, DataLocation, Kind, Pack, PackManifest};

//-----------------------------------------------------
// JSON files: packs
//-----------------------------------------------------

pub const BASE: &str = r#"{"version":"0.1.0"}"#;
pub const ICE: &str = r#"{"version":"0.1.0","depends_on":["base"]}"#;

//-----------------------------------------------------
// Packs
//-----------------------------------------------------

pub fn pack(name: &str) -> Pack {
    Pack {
        dir: PathBuf::from("packs").join(name),
        name: String::from(name),
        manifest: PackManifest {
            format_version: None,
            version: String::from("0.1.0"),
            description: None,
            depends_on: Vec::new(),
        },
        data_files: Vec::new(),
    }
}

pub fn pack_with(name: &str, files: Vec<DataFile>) -> Pack {
    let mut pack = pack(name);
    pack.data_files = files;
    pack
}

//-----------------------------------------------------
// Data files
//-----------------------------------------------------

pub fn data_file(kind: Kind, name: &str, file: &str) -> DataFile {
    DataFile {
        path: PathBuf::from(file),
        location: DataLocation {
            kind,
            name: String::from(name),
        },
    }
}

pub fn terrain_file(name: &str, file: &str) -> DataFile {
    data_file(Kind::Terrain, name, file)
}

pub fn entity_file(name: &str, file: &str) -> DataFile {
    data_file(Kind::Entity, name, file)
}
