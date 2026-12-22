//! An assignment slot beyond the frame is distinct from an unbound slot,
//! and construction reads a child slot only after its permit.

use std::convert::Infallible;

use zetesis_core::ValueNodeRef;
use zetesis_core::catalog::{
    AssignmentError, AssignmentFailure, Limits, TermAssignment, TermKey, VocabularyBuilder,
};

const PERMIT: fn() -> Result<(), Infallible> = || Ok(());

/// The number of slots in the frame of [`frame`].
const LEN: usize = 3;

/// A vocabulary and a frame of [`LEN`] slots: slot 0 holds the number 7,
/// slots 1 and 2 are unbound. The tests refuse slot 3, the first beyond
/// the frame, and slot 5, whose index differs from the frame's length.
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
    values.resize_with(LEN, 1 << 20, PERMIT).unwrap();
    values.set_with(0, &seven, PERMIT).unwrap();
    (builder, values)
}

/// Construct the pair of slot 0 and slot `child`.
fn pair(
    builder: &mut VocabularyBuilder,
    values: &TermAssignment,
    child: usize,
) -> Result<TermKey, AssignmentFailure<Infallible>> {
    builder.construct_term_with(
        ValueNodeRef::Tuple { arity: 2 },
        values.as_slice(),
        &[0, child],
        Limits::default(),
        PERMIT,
    )
}

#[test]
fn construction_refuses_an_unbound_child_slot() {
    let (mut builder, values) = frame();
    assert!(matches!(
        pair(&mut builder, &values, 1),
        Err(AssignmentFailure::Assignment(AssignmentError::Unbound {
            slot: 1
        }))
    ));
}

#[test]
fn construction_refuses_a_child_slot_beyond_the_frame() {
    let (mut builder, values) = frame();
    for slot in [LEN, 5] {
        assert!(
            matches!(
                pair(&mut builder, &values, slot),
                Err(AssignmentFailure::Assignment(AssignmentError::Slot {
                    slot: refused,
                    len: LEN
                })) if refused == slot
            ),
            "slot {slot}"
        );
    }
}

#[test]
fn presence_refuses_a_slot_beyond_the_frame() {
    let (_, values) = frame();
    for slot in [LEN, 5] {
        assert_eq!(
            values.as_slice().is_bound(slot),
            Err(AssignmentError::Slot { slot, len: LEN })
        );
    }
}

#[test]
fn presence_reports_an_unbound_slot_as_absent() {
    let (_, values) = frame();
    assert_eq!(values.as_slice().is_bound(1), Ok(false));
}

#[test]
fn construction_reads_a_child_slot_after_its_permit() {
    // Validation asks one permit before its scope check and one before it
    // reads each child slot. So the unbound slot 1 is refused after the
    // second permit, and a refusal of that permit stops before the read.
    let (mut builder, values) = frame();
    let mut permits = 0;
    let unbound = builder.construct_term_with(
        ValueNodeRef::Tuple { arity: 1 },
        values.as_slice(),
        &[1],
        Limits::default(),
        || {
            permits += 1;
            Ok::<(), Infallible>(())
        },
    );
    assert!(matches!(
        unbound,
        Err(AssignmentFailure::Assignment(AssignmentError::Unbound {
            slot: 1
        }))
    ));
    assert_eq!(permits, 2);
    let mut permits = 0;
    let stopped = builder.construct_term_with(
        ValueNodeRef::Tuple { arity: 1 },
        values.as_slice(),
        &[1],
        Limits::default(),
        || {
            permits += 1;
            if permits == 2 { Err(()) } else { Ok(()) }
        },
    );
    assert!(matches!(stopped, Err(AssignmentFailure::Stopped(()))));
}
