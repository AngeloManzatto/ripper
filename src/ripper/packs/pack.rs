//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use serde::Deserialize;
use std::path::PathBuf;

//-----------------------------------------------------
// Kind
//-----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Terrain,
    Entity,
}

//-----------------------------------------------------
// Kind impl
//-----------------------------------------------------

impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Terrain, Kind::Entity];

    /// The folder name that holds this kind's files inside a pack.
    pub fn folder(self) -> &'static str {
        match self {
            Kind::Terrain => "terrain",
            Kind::Entity => "entity",
        }
    }

    /// The kind that owns a folder name, or `None` if no kind does.
    pub fn from_folder(name: &str) -> Option<Kind> {
        for kind in Kind::ALL {
            if kind.folder() == name {
                return Some(kind);
            }
        }
        Kind::ALL.into_iter().find(|&kind| kind.folder() == name)
    }
}

//-----------------------------------------------------
// Data Location
//-----------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
pub struct DataLocation {
    pub kind: Kind,
    pub name: String, // path below the kind, no ".json", folders joined by '/'
}

//-----------------------------------------------------
// Data Location  impl
//-----------------------------------------------------

impl DataLocation {
    pub fn id(&self, pack: &str) -> String {
        format!("{pack}:{}", self.name)
    }
}

//-----------------------------------------------------
// Pack Manifest
//-----------------------------------------------------
#[derive(Debug)]
pub struct DataFile {
    pub path: PathBuf,
    pub location: DataLocation,
}

//-----------------------------------------------------
// Pack Manifest
//-----------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackManifest {
    pub format_version: Option<u32>,
    pub version: String,
    pub description: Option<String>,
    #[serde(default)]
    pub depends_on: Vec<String>,
}

//-----------------------------------------------------
// Pack
//-----------------------------------------------------

#[derive(Debug)]
pub struct Pack {
    pub dir: PathBuf,
    pub name: String,
    pub manifest: PackManifest,
    pub data_files: Vec<DataFile>,
}
