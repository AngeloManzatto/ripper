//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::path::{Path, PathBuf};

use crate::ripper::content::defs::terrain::TerrainDef;
use crate::ripper::core::color::Color;

use crate::ripper::content::ids::MAX_DEFS_PER_KIND;

use super::super::rules::{check_count, check_counts, validate_defs, validate_unique_glyphs};

use crate::ripper::content::RegistryDefs;
use crate::ripper::content::defs::entity::EntityDef;
use crate::ripper::content::defs::sound::{SoundDef, Wave};
use crate::ripper::content::sprite::SpriteCell;
use crate::ripper::core::error::FileError;
use crate::ripper::core::grid::Grid;
use crate::ripper::test_support::{empty, wall};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn terrain(id: &str, glyph: Option<char>) -> TerrainDef {
    TerrainDef {
        id: String::from(id),
        glyph,
        fg_color: Color::from_hex("#ffffff").unwrap(),
        bg_color: Color::from_hex("#000000").unwrap(),
        walkable: true,
        transparent: true,
    }
}

//-----------------------------------------------------
// Validate unique glyphs
//-----------------------------------------------------

#[test]
fn different_glyphs_are_fine() {
    let mut errors = Vec::new();
    let terrains = vec![
        terrain("base:wall", Some('#')),
        terrain("base:empty", Some('.')),
    ];

    validate_unique_glyphs(&terrains, Path::new("packs"), &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn the_same_glyph_twice_is_one_error_that_names_both_terrains() {
    let mut errors = Vec::new();
    let terrains = vec![
        terrain("base:wall", Some('#')),
        terrain("ice:rock", Some('#')),
    ];

    validate_unique_glyphs(&terrains, Path::new("packs"), &mut errors);

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, PathBuf::from("packs"));
    assert!(errors[0].message.contains("base:wall"));
    assert!(errors[0].message.contains("ice:rock"));
}

#[test]
fn terrains_without_a_glyph_never_conflict() {
    let mut errors = Vec::new();
    let terrains = vec![terrain("base:a", None), terrain("base:b", None)];

    validate_unique_glyphs(&terrains, Path::new("packs"), &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn three_terrains_sharing_a_glyph_give_two_errors() {
    let mut errors = Vec::new();
    let terrains = vec![
        terrain("base:a", Some('#')),
        terrain("base:b", Some('#')),
        terrain("base:c", Some('#')),
    ];

    validate_unique_glyphs(&terrains, Path::new("packs"), &mut errors);

    assert_eq!(errors.len(), 2);
}

#[test]
fn no_terrains_are_fine() {
    let mut errors = Vec::new();

    validate_unique_glyphs(&[], Path::new("packs"), &mut errors);

    assert!(errors.is_empty());
}

//-----------------------------------------------------
// Check count
//-----------------------------------------------------

#[test]
fn up_to_the_limit_is_fine() {
    let mut errors = Vec::new();

    check_count("terrain", 0, Path::new("packs"), &mut errors);
    check_count(
        "terrain",
        MAX_DEFS_PER_KIND,
        Path::new("packs"),
        &mut errors,
    );

    assert!(errors.is_empty());
}

#[test]
fn over_the_limit_is_an_error_that_shows_the_count() {
    let mut errors = Vec::new();

    check_count(
        "terrain",
        MAX_DEFS_PER_KIND + 1,
        Path::new("packs"),
        &mut errors,
    );

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path, PathBuf::from("packs"));
    assert!(
        errors[0]
            .message
            .contains(&(MAX_DEFS_PER_KIND + 1).to_string())
    );
}

#[test]
fn the_error_names_the_kind_that_is_over() {
    let mut errors = Vec::new();

    check_count(
        "entity",
        MAX_DEFS_PER_KIND + 1,
        Path::new("packs"),
        &mut errors,
    );

    assert!(errors[0].message.contains("entity"));
}

fn terrains(count: usize) -> Vec<TerrainDef> {
    (0..count).map(|_| empty()).collect()
}

fn entities(count: usize) -> Vec<EntityDef> {
    (0..count)
        .map(|n| {
            EntityDef::new(
                format!("base:e{n}"),
                1,
                Grid::new(1, 1, SpriteCell::default()),
                Grid::new(1, 1, true),
            )
        })
        .collect()
}

fn sounds(count: usize) -> Vec<SoundDef> {
    (0..count)
        .map(|n| SoundDef {
            id: format!("base:s{n}"),
            wave: Wave::Sine,
            frequency: 440.0,
            duration_ms: 100,
            volume: 0.5,
        })
        .collect()
}

fn counted(defs: &RegistryDefs) -> Vec<FileError> {
    let mut errors = Vec::new();
    check_counts(defs, Path::new("packs"), &mut errors);
    errors
}

#[test]
fn every_kind_at_its_limit_is_fine() {
    let defs = RegistryDefs {
        terrains: terrains(MAX_DEFS_PER_KIND),
        entities: entities(MAX_DEFS_PER_KIND),
        sounds: sounds(MAX_DEFS_PER_KIND),
        events: vec![],
        actions: vec![],
    };

    assert!(counted(&defs).is_empty());
}

#[test]
fn too_many_terrains_is_an_error_that_names_the_kind() {
    let defs = RegistryDefs {
        terrains: terrains(MAX_DEFS_PER_KIND + 1),
        ..Default::default()
    };

    let errors = counted(&defs);

    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("terrain definitions"));
}

#[test]
fn too_many_entities_is_an_error_that_names_the_kind() {
    let defs = RegistryDefs {
        entities: entities(MAX_DEFS_PER_KIND + 1),
        ..Default::default()
    };

    let errors = counted(&defs);

    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("entity definitions"));
}

#[test]
fn too_many_sounds_is_an_error_that_names_the_kind() {
    let defs = RegistryDefs {
        sounds: sounds(MAX_DEFS_PER_KIND + 1),
        ..Default::default()
    };

    let errors = counted(&defs);

    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("sound definitions"));
}

#[test]
fn every_kind_over_its_limit_is_reported_together() {
    let defs = RegistryDefs {
        terrains: terrains(MAX_DEFS_PER_KIND + 1),
        entities: entities(MAX_DEFS_PER_KIND + 1),
        sounds: sounds(MAX_DEFS_PER_KIND + 1),
        events: vec![],
        actions: vec![]
    };

    assert_eq!(counted(&defs).len(), 3);
}

#[test]
fn validate_defs_runs_every_rule() {
    let defs = RegistryDefs {
        terrains: vec![wall(), wall()],
        sounds: sounds(MAX_DEFS_PER_KIND + 1),
        ..Default::default()
    };
    let mut errors = Vec::new();

    validate_defs(&defs, Path::new("packs"), &mut errors);

    // the two walls share a glyph, and there are too many sounds
    assert_eq!(errors.len(), 2);
}

#[test]
fn validate_defs_accepts_clean_definitions() {
    let mut errors = Vec::new();

    validate_defs(&RegistryDefs::default(), Path::new("packs"), &mut errors);

    assert!(errors.is_empty());
}

#[test]
fn event_definition_count_limit_is_checked() {
    use crate::ripper::content::RegistryDefs;
    use crate::ripper::content::defs::event::EventDef;
    use crate::ripper::content::ids::MAX_DEFS_PER_KIND;
    use crate::ripper::core::schema::{PayloadSchema, SchemaField};
    use crate::ripper::loader::rules::check_counts;
    use std::path::Path;

    let schema = PayloadSchema::new(Vec::<SchemaField>::new()).unwrap();

    let event = EventDef::new("base:test_event".to_string(), schema);

    let defs = RegistryDefs {
        events: vec![event; MAX_DEFS_PER_KIND + 1],
        ..Default::default()
    };

    let mut errors = Vec::new();

    check_counts(&defs, Path::new("packs"), &mut errors);

    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("event definitions"));
}

#[test]
fn action_definition_count_limit_is_checked() {
    use crate::ripper::content::RegistryDefs;
    use crate::ripper::content::defs::action::ActionDef;
    use crate::ripper::content::ids::MAX_DEFS_PER_KIND;
    use crate::ripper::core::schema::{
        PayloadSchema, SchemaField,
    };
    use crate::ripper::loader::rules::check_counts;
    use std::path::Path;

    let schema = PayloadSchema::new(
        Vec::<SchemaField>::new()
    ).unwrap();

    let action = ActionDef::new(
        "base:test_action".to_string(),
        schema,
    );

    let defs = RegistryDefs {
        actions: vec![action; MAX_DEFS_PER_KIND + 1],
        ..Default::default()
    };

    let mut errors = Vec::new();

    check_counts(
        &defs,
        Path::new("packs"),
        &mut errors,
    );

    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("action definitions"));
}