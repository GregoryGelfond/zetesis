//! An assignment slot beyond the frame is distinct from an unbound slot.

use std::convert::Infallible;

use zetesis_core::ValueNodeRef;
use zetesis_core::catalog::{
    AssignmentError, AssignmentFailure, Limits, TermAssignment, VocabularyBuilder,
};

const PERMIT: fn() -> Result<(), Infallible> = || Ok(());

/// A vocabulary and a two-slot frame: slot 0 holds the number 7 and slot 1
/// is unbound.
fn frame() -> (VocabularyBuilder, TermAssignment) {
    let mut builder = VocabularyBuilder::new(1 << 20).unwrap();
    let empty = builder.read().assignment();
    let seven = builder
        .construct_term_with(
            ValueNodeRef::Number(7),
            empty.as_slice(),
            &[],
            Limits::default(),
            PERMIT,
        )
        .unwrap();
    let mut values = builder.read().assignment();
    values.resize_with(2, 1 << 20, PERMIT).unwrap();
    values.set_with(0, &seven, PERMIT).unwrap();
    (builder, values)
}

#[test]
fn construction_refuses_an_unbound_child_slot() {
    let (mut builder, values) = frame();
    assert!(matches!(
        builder.construct_term_with(
            ValueNodeRef::Tuple { arity: 2 },
            values.as_slice(),
            &[0, 1],
            Limits::default(),
            PERMIT,
        ),
        Err(AssignmentFailure::Assignment(AssignmentError::Unbound {
            slot: 1
        }))
    ));
}

#[test]
fn construction_refuses_a_child_slot_beyond_the_frame() {
    let (mut builder, values) = frame();
    assert!(matches!(
        builder.construct_term_with(
            ValueNodeRef::Tuple { arity: 2 },
            values.as_slice(),
            &[0, 2],
            Limits::default(),
            PERMIT,
        ),
        Err(AssignmentFailure::Assignment(AssignmentError::Slot {
            slot: 2,
            len: 2
        }))
    ));
}

#[test]
fn presence_refuses_a_slot_beyond_the_frame() {
    let (_, values) = frame();
    assert_eq!(
        values.as_slice().is_bound(2),
        Err(AssignmentError::Slot { slot: 2, len: 2 })
    );
}
