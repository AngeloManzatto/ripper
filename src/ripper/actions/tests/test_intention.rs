//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::actions::ActionIntent;
use crate::ripper::core::position::Offset;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn movement_intention_preserves_offset() {
    let displacement = Offset::new(-2, 3);

    let intention = ActionIntent::Move {
        offset: displacement,
    };

    assert!(matches!(
        intention,
        ActionIntent::Move { offset }
            if offset == displacement
    ));
}

#[test]
fn different_offsets_produce_different_intentions() {
    let first = ActionIntent::Move {
        offset: Offset::new(-1, 0),
    };

    let second = ActionIntent::Move {
        offset: Offset::new(1, 0),
    };

    assert_ne!(first, second);
}

#[test]
fn wait_is_distinct_from_zero_displacement() {
    let wait = ActionIntent::Wait;

    let movement = ActionIntent::Move {
        offset: Offset::new(0, 0),
    };

    assert_ne!(wait, movement);
}

#[test]
fn movement_intention_does_not_restrict_displacement() {
    let displacement = Offset::new(100, -200);

    let intention = ActionIntent::Move {
        offset: displacement,
    };

    assert!(matches!(
        intention,
        ActionIntent::Move { offset }
            if offset == displacement
    ));
}
