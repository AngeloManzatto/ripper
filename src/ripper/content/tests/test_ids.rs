//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::HashSet;

use super::super::defs::entity::EntityDef;
use super::super::defs::terrain::TerrainDef;
use super::super::ids::{EntityDefId, Id, SoundDefId, TerrainDefId};

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

fn is_copy<T: Copy>() {}

#[test]
fn an_id_is_copy_whatever_it_points_to() {
    is_copy::<Id<TerrainDef>>();
    is_copy::<Id<EntityDef>>();
}

fn is_eq<T: Eq>() {}
fn is_hash<T: std::hash::Hash>() {}

#[test]
fn an_id_can_be_compared_whatever_it_points_to() {
    is_eq::<Id<TerrainDef>>();
    is_eq::<Id<EntityDef>>();
}

#[test]
fn an_id_can_be_hashed_whatever_it_points_to() {
    is_hash::<Id<TerrainDef>>();
    is_hash::<Id<EntityDef>>();
}

fn is_debug<T: std::fmt::Debug>() {}

#[test]
fn an_id_can_be_printed_whatever_it_points_to() {
    is_debug::<Id<TerrainDef>>();
    is_debug::<Id<EntityDef>>();
}

#[test]
fn a_generic_id_remembers_its_position() {
    assert_eq!(TerrainDefId::from_position(7).position(), 7);
}

#[test]
fn generic_ids_with_the_same_position_are_equal() {
    assert_eq!(
        TerrainDefId::from_position(2),
        TerrainDefId::from_position(2)
    );
    assert_ne!(
        TerrainDefId::from_position(2),
        TerrainDefId::from_position(3)
    );
}

#[test]
fn the_last_position_a_generic_id_can_hold_is_65535() {
    assert_eq!(TerrainDefId::from_position(65535).position(), 65535);
}

#[test]
#[should_panic(expected = "a table holds at most 65536 definitions")]
fn a_generic_id_refuses_a_position_past_the_last_one() {
    TerrainDefId::from_position(65536);
}

#[test]
fn a_generic_id_prints_as_its_number() {
    assert_eq!(format!("{:?}", TerrainDefId::from_position(7)), "Id(7)");
}

#[test]
fn a_generic_id_can_be_copied_and_both_copies_stay_usable() {
    let first = TerrainDefId::from_position(4);
    let second = first;

    assert_eq!(first, second);
}

#[test]
fn equal_ids_count_once_in_a_set() {
    let mut set = HashSet::new();
    set.insert(TerrainDefId::from_position(1));
    set.insert(TerrainDefId::from_position(1));
    set.insert(TerrainDefId::from_position(2));

    assert_eq!(set.len(), 2);
}

fn is_ord<T: Ord>() {}

#[test]
fn an_id_can_be_ordered_whatever_it_points_to() {
    is_ord::<Id<TerrainDef>>();
    is_ord::<Id<EntityDef>>();
}

#[test]
fn an_id_made_with_new_remembers_its_position() {
    assert_eq!(TerrainDefId::new(7).position(), 7);
}

#[test]
fn new_and_from_position_make_the_same_id() {
    assert_eq!(TerrainDefId::new(3), TerrainDefId::from_position(3));
}

#[test]
fn an_id_can_be_made_in_a_constant() {
    const SEVEN: TerrainDefId = TerrainDefId::new(7);

    assert_eq!(SEVEN.position(), 7);
}

#[test]
fn ids_are_ordered_by_position() {
    assert!(TerrainDefId::new(0) < TerrainDefId::new(1));
    assert!(TerrainDefId::new(5) > TerrainDefId::new(2));
    assert_eq!(
        TerrainDefId::new(4).cmp(&TerrainDefId::new(4)),
        std::cmp::Ordering::Equal
    );
}

#[test]
fn the_per_kind_ids_are_generic_ids_of_their_kind() {
    let terrain: Id<TerrainDef> = TerrainDefId::new(1);
    let entity: Id<EntityDef> = EntityDefId::new(1);

    assert_eq!(terrain.position(), entity.position());
}

#[test]
fn a_sound_id_keeps_its_position() {
    assert_eq!(SoundDefId::new(3).position(), 3);
}
