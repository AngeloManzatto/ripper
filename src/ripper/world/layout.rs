//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashMap;

use crate::ripper::content::Registry;
use crate::ripper::content::defs::terrain::TerrainDef;
use crate::ripper::content::ids::TerrainDefId;
use crate::ripper::core::grid::Grid;
use crate::ripper::core::position::Position;

//-----------------------------------------------------
// Layout Error
//-----------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
pub enum LayoutError {
    Empty,
    RaggedRow {
        row: usize,
        expected: usize,
        found: usize,
    },
    UnknownGlyph {
        row: usize,
        col: usize,
        glyph: char,
    },
}

//-----------------------------------------------------
// Glyphs
//-----------------------------------------------------

/// Which terrain each glyph writes. Terrains without a glyph cannot be written in text.
fn terrains_by_glyph(registry: &Registry) -> HashMap<char, TerrainDefId> {
    let mut by_glyph = HashMap::new();

    for (position, terrain) in registry.table::<TerrainDef>().iter().enumerate() {
        if let Some(glyph) = terrain.glyph {
            by_glyph.insert(glyph, TerrainDefId::from_position(position));
        }
    }

    by_glyph
}

//-----------------------------------------------------
// Parse layout
//-----------------------------------------------------

pub fn parse_layout(
    text: &str,
    registry: &Registry,
) -> Result<Grid<TerrainDefId>, Vec<LayoutError>> {
    // Extract lines into a vector of strings
    let rows: Vec<&str> = text.lines().collect();

    // Check for no empty grid definition
    if rows.is_empty() || rows[0].is_empty() {
        return Err(vec![LayoutError::Empty]);
    }

    let by_glyph = terrains_by_glyph(registry);
    let width = rows[0].chars().count();
    let mut grid = Grid::new(width, rows.len(), TerrainDefId::new(0));
    let mut errors = Vec::new();

    for (row, line) in rows.iter().enumerate() {
        let found = line.chars().count();
        if found != width {
            errors.push(LayoutError::RaggedRow {
                row,
                expected: width,
                found,
            });
            continue;
        }
        for (col, glyph) in line.chars().enumerate() {
            match by_glyph.get(&glyph) {
                Some(&id) => {
                    if let Some(cell) = grid.get_mut(Position::new(row, col)) {
                        *cell = id;
                    }
                }
                None => errors.push(LayoutError::UnknownGlyph { row, col, glyph }),
            }
        }
    }

    if errors.is_empty() {
        Ok(grid)
    } else {
        Err(errors)
    }
}
