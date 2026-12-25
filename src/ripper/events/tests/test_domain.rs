//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::namespace::NamespaceAuthority;
use crate::ripper::core::position::Position;

use crate::ripper::events::{DomainEvent, EntityRelocated, NativeEvent};

use crate::ripper::world::components::location::Location;
use crate::ripper::world::ids::{EntityId, LevelId};

//-----------------------------------------------------
// Test helper
//-----------------------------------------------------

fn test_ids() -> (EntityId, LevelId, LevelId) {
    let mut authority = NamespaceAuthority::new();

    let entity_namespace = authority.allocate().unwrap().id();

    let level_namespace = authority.allocate().unwrap().id();

    (
        EntityId::new(entity_namespace, 0),
        LevelId::new(level_namespace, 0),
        LevelId::new(level_namespace, 1),
    )
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn relocation_event_preserves_entity_and_locations() {
    let (entity, level, _) = test_ids();

    let origin = Location::new(level, Position::new(0, 0));

    let destination = Location::new(level, Position::new(0, 1));

    let event = EntityRelocated::new(entity, origin, destination).unwrap();

    assert_eq!(event.entity_id(), entity);
    assert_eq!(event.origin(), origin);
    assert_eq!(event.destination(), destination);
}

#[test]
fn unchanged_location_produces_no_relocation_event() {
    let (entity, level, _) = test_ids();

    let location = Location::new(level, Position::new(2, 3));

    assert!(EntityRelocated::new(entity, location, location,).is_none());
}

#[test]
fn relocation_event_accepts_cross_level_change() {
    let (entity, level_a, level_b) = test_ids();

    let position = Position::new(0, 0);

    let origin = Location::new(level_a, position);

    let destination = Location::new(level_b, position);

    let event = EntityRelocated::new(entity, origin, destination).unwrap();

    assert_eq!(event.origin().position(), event.destination().position());

    assert_ne!(event.origin().level_id(), event.destination().level_id());
}

#[test]
fn domain_event_preserves_relocation_payload() {
    let (entity, level, _) = test_ids();

    let payload = EntityRelocated::new(
        entity,
        Location::new(level, Position::new(0, 0)),
        Location::new(level, Position::new(1, 0)),
    )
    .unwrap();

    let event = DomainEvent::Native(
        NativeEvent::EntityRelocated(payload)
    );

    assert!(matches!(
        event,
        DomainEvent::Native(NativeEvent::EntityRelocated(relocation))
            if relocation == payload
    ));
}
