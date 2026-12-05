//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::content::Registry;
use crate::ripper::content::ids::TerrainId;
use crate::ripper::core::grid::Grid;

use super::layout::{LayoutError, parse_layout};

//-----------------------------------------------------
// Level
//-----------------------------------------------------

#[derive(Debug)]
pub struct Level {
    registry: Arc<Registry>,
    terrain: Grid<TerrainId>,
}

impl Level {
    pub fn from_layout(text: &str, registry: Arc<Registry>) -> Result<Level, Vec<LayoutError>> {
        let terrain = parse_layout(text, &registry)?;
        Ok(Level { registry, terrain })
    }

    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    pub fn terrain(&self) -> &Grid<TerrainId> {
        &self.terrain
    }
}