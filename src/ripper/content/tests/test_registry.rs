//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::defs::entity::EntityDef;
use super::super::defs::sound::{SoundDef, Wave};
use super::super::defs::terrain::TerrainDef;
use super::super::ids::{EntityDefId, MAX_DEFS_PER_KIND, SoundDefId, TerrainDefId};
use super::super::registry::{Registered, Registry, RegistryDefs};
use super::super::sprite::SpriteCell;
use super::super::table::Named;

use crate::ripper::core::color::Color;
use crate::ripper::core::grid::Grid;
use crate::ripper::test_support::{EMPTY_ID, WALL_ID, base_registry, empty, wall};

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn terrain(id: &str) -> TerrainDef {
    TerrainDef {
        id: String::from(id),
        glyph: None,
        fg_color: Color::new(1, 2, 3),
        bg_color: Color::new(4, 5, 6),
        walkable: true,
        transparent: false,
    }
}

fn entity(id: &str) -> EntityDef {
    EntityDef::new(
        String::from(id),
        1,
        Grid::new(1, 1, SpriteCell::default()),
        Grid::new(1, 1, true),
    )
}

fn terrains(count: usize) -> Vec<TerrainDef> {
    (0..count).map(|n| terrain(&format!("base:t{n}"))).collect()
}

fn entities(count: usize) -> Vec<EntityDef> {
    (0..count).map(|n| entity(&format!("base:e{n}"))).collect()
}

// helper, next to terrains(count) and entities(count)
fn sounds(count: usize) -> Vec<SoundDef> {
    (0..count)
        .map(|n| SoundDef {
            id: format!("base:s{n}"),
            ..beep()
        })
        .collect()
}

fn beep() -> SoundDef {
    SoundDef {
        id: String::from("base:beep"),
        wave: Wave::Square,
        frequency: 440.0,
        duration_ms: 120,
        volume: 0.5,
    }
}

fn click() -> SoundDef {
    SoundDef {
        id: String::from("base:click"),
        wave: Wave::Triangle,
        frequency: 880.0,
        duration_ms: 30,
        volume: 0.3,
    }
}

//-----------------------------------------------------
// Holding definitions
//-----------------------------------------------------

#[test]
fn a_registry_holds_the_terrains_it_is_given() {
    let registry = Registry::new(RegistryDefs {
        terrains: vec![terrain("base:empty"), terrain("base:wall")],
        ..Default::default()
    });

    assert_eq!(registry.table::<TerrainDef>().len(), 2);
}

#[test]
fn a_registry_holds_the_entities_it_is_given() {
    let registry = Registry::new(RegistryDefs {
        entities: vec![
            entity("base:player"),
            entity("base:goblin"),
            entity("base:tree"),
        ],
        ..Default::default()
    });

    assert_eq!(registry.table::<EntityDef>().len(), 3);
}

#[test]
fn a_registry_made_from_nothing_is_empty() {
    let registry = Registry::new(RegistryDefs::default());

    assert!(registry.table::<TerrainDef>().is_empty());
    assert!(registry.table::<EntityDef>().is_empty());
}

#[test]
fn a_registry_keeps_terrains_and_entities_apart() {
    let registry = Registry::new(RegistryDefs {
        terrains: vec![terrain("base:wall")],
        entities: vec![entity("base:goblin"), entity("base:tree")],
        sounds: vec![click(), beep()],
        events: vec![],
        actions: vec![]
    });

    assert_eq!(registry.table::<TerrainDef>().len(), 1);
    assert_eq!(registry.table::<EntityDef>().len(), 2);
    assert_eq!(registry.table::<SoundDef>().len(), 2);
}

#[test]
fn a_registry_without_entities_has_none() {
    let registry = Registry::new(RegistryDefs {
        terrains: vec![terrain("base:wall")],
        ..Default::default()
    });

    assert!(registry.table::<EntityDef>().is_empty());
}

//-----------------------------------------------------
// Limits
//-----------------------------------------------------

#[test]
fn the_limit_is_what_a_u16_id_can_reach() {
    assert_eq!(MAX_DEFS_PER_KIND, 65536);
}

#[test]
fn a_registry_can_hold_exactly_the_limit() {
    let registry = Registry::new(RegistryDefs {
        terrains: terrains(MAX_DEFS_PER_KIND),
        ..Default::default()
    });

    assert_eq!(registry.table::<TerrainDef>().len(), MAX_DEFS_PER_KIND);
}

#[test]
#[should_panic(expected = "too many terrain definitions")]
fn a_registry_refuses_more_terrains_than_the_limit() {
    Registry::new(RegistryDefs {
        terrains: terrains(MAX_DEFS_PER_KIND + 1),
        ..Default::default()
    });
}

#[test]
#[should_panic(expected = "too many entity definitions")]
fn a_registry_refuses_more_entities_than_the_limit() {
    Registry::new(RegistryDefs {
        entities: entities(MAX_DEFS_PER_KIND + 1),
        ..Default::default()
    });
}

//-----------------------------------------------------
// Kinds
//-----------------------------------------------------

#[test]
fn each_kind_knows_its_name() {
    assert_eq!(TerrainDef::NAME, "terrain");
    assert_eq!(EntityDef::NAME, "entity");
}

//-----------------------------------------------------
// Lookups
//-----------------------------------------------------

#[test]
fn a_terrain_id_gives_back_its_definition() {
    let registry = Registry::new(RegistryDefs {
        terrains: vec![terrain("base:empty"), terrain("base:wall")],
        ..Default::default()
    });

    let id: TerrainDefId = registry.id_of("base:wall").unwrap();

    assert_eq!(registry.get(id).id, "base:wall");
}

#[test]
fn an_entity_id_gives_back_its_definition() {
    let registry = Registry::new(RegistryDefs {
        entities: vec![entity("base:player"), entity("base:goblin")],
        ..Default::default()
    });

    let id: EntityDefId = registry.id_of("base:goblin").unwrap();

    assert_eq!(registry.get(id).name(), "base:goblin");
}

#[test]
fn a_generic_lookup_can_name_its_kind_instead() {
    let registry = Registry::new(RegistryDefs {
        entities: vec![entity("base:player"), entity("base:goblin")],
        ..Default::default()
    });

    assert_eq!(
        registry.id_of::<EntityDef>("base:goblin"),
        Some(EntityDefId::new(1))
    );
}

#[test]
fn a_lookup_of_an_unknown_terrain_name_finds_nothing() {
    let registry = Registry::new(RegistryDefs::default());

    assert_eq!(registry.id_of::<TerrainDef>("base:lava"), None);
}

#[test]
fn a_lookup_of_an_unknown_entity_name_finds_nothing() {
    let registry = Registry::new(RegistryDefs {
        entities: vec![entity("base:goblin")],
        ..Default::default()
    });

    assert_eq!(registry.id_of::<EntityDef>("base:dragon"), None);
}

#[test]
#[should_panic(expected = "terrain id out of range")]
fn a_terrain_id_out_of_range_is_refused() {
    let registry = Registry::new(RegistryDefs::default());

    registry.get(TerrainDefId::new(0));
}

#[test]
#[should_panic(expected = "entity id out of range")]
fn an_entity_id_out_of_range_is_refused() {
    let registry = Registry::new(RegistryDefs::default());

    registry.get(EntityDefId::new(0));
}

#[test]
fn the_fixture_ids_point_at_the_fixture_terrains() {
    let registry = base_registry();

    assert_eq!(registry.get(EMPTY_ID).id, "base:empty");
    assert_eq!(registry.get(WALL_ID).id, "base:wall");
    assert_eq!(registry.id_of::<TerrainDef>("base:wall"), Some(WALL_ID));
}

#[test]
fn a_registry_gives_back_a_sound_by_its_id() {
    let registry = Registry::new(RegistryDefs {
        sounds: vec![beep(), click()],
        ..Default::default()
    });

    assert_eq!(registry.get(SoundDefId::new(0)).id, "base:beep");
    assert_eq!(registry.get(SoundDefId::new(1)).id, "base:click");
}

#[test]
fn sounds_and_terrains_do_not_mix() {
    let registry = Registry::new(RegistryDefs {
        terrains: vec![empty(), wall()],
        sounds: vec![beep()],
        ..Default::default()
    });

    assert_eq!(registry.get(TerrainDefId::new(1)).id, "base:wall");
    assert_eq!(registry.get(SoundDefId::new(0)).id, "base:beep");
}

#[test]
#[should_panic(expected = "too many sound definitions")]
fn a_registry_refuses_more_sounds_than_the_limit() {
    Registry::new(RegistryDefs {
        sounds: sounds(MAX_DEFS_PER_KIND + 1),
        ..Default::default()
    });
}

#[test]
fn a_sound_name_gives_back_its_id_and_definition() {
    let registry = Registry::new(RegistryDefs {
        sounds: vec![beep(), click()],
        ..Default::default()
    });

    let id: SoundDefId = registry.id_of("base:click").unwrap();

    assert_eq!(id, SoundDefId::new(1));
    assert_eq!(registry.get(id).name(), "base:click");
}

#[test]
fn a_lookup_of_an_unknown_sound_name_finds_nothing() {
    let registry = Registry::new(RegistryDefs {
        sounds: vec![beep()],
        ..Default::default()
    });

    assert_eq!(registry.id_of::<SoundDef>("base:boom"), None);
}

#[test]
#[should_panic(expected = "sound id out of range")]
fn a_sound_id_out_of_range_is_refused() {
    let registry = Registry::new(RegistryDefs::default());

    registry.get(SoundDefId::new(0));
}

//-----------------------------------------------------
// Safe lookups
//-----------------------------------------------------

#[test]
fn try_get_returns_an_existing_terrain_definition() {
    let registry = base_registry();

    let def = registry.try_get(WALL_ID).unwrap();

    assert_eq!(def.id, "base:wall");
}

#[test]
fn try_get_returns_an_existing_entity_definition() {
    let registry = Registry::new(RegistryDefs {
        entities: vec![entity("base:goblin")],
        ..Default::default()
    });

    let id = EntityDefId::new(0);

    let def = registry.try_get(id).unwrap();

    assert_eq!(def.name(), "base:goblin");
}

#[test]
fn try_get_returns_none_for_an_unknown_entity_definition() {
    let registry = Registry::new(RegistryDefs {
        entities: vec![entity("base:goblin")],
        ..Default::default()
    });

    assert!(registry.try_get(EntityDefId::new(1)).is_none());
}

#[test]
fn try_get_returns_none_for_an_empty_registry() {
    let registry = Registry::new(RegistryDefs::default());

    assert!(registry.try_get(EntityDefId::new(0)).is_none());
    assert!(registry.try_get(TerrainDefId::new(0)).is_none());
}
