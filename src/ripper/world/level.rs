//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use crate::ripper::content::Registry;
use crate::ripper::content::ids::TerrainDefId;
use crate::ripper::core::grid::Grid;

use super::layout::{LayoutError, parse_layout};

//-----------------------------------------------------
// Level
//-----------------------------------------------------

#[derive(Debug)]
pub struct Level {
    registry: Arc<Registry>,
    terrain: Grid<TerrainDefId>,
}

impl Level {
    pub fn from_layout(text: &str, registry: Arc<Registry>) -> Result<Level, Vec<LayoutError>> {
        let terrain = parse_layout(text, &registry)?;
        Ok(Level { registry, terrain })
    }

    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    pub fn terrain(&self) -> &Grid<TerrainDefId> {
        &self.terrain
    }
}
