use super::*;
use crate::{Node, test_support::theory};

#[test]
fn fresh_private_knowledge_matches_the_existing_constructor() {
    let theory = theory(
        3,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::and_pair([0, 1]),
            Node::implies(3, 2),
        ],
        vec![4],
    );
    let index = Narrower::new(&theory);
    let expected: Known<u16> = index.root_known();
    let mut temporary = Temporary::default();
    let actual: Known<u16> = index
        .minimized_known(&mut Meter::local(u64::MAX), &mut temporary)
        .unwrap();
    assert_eq!(actual.masks.slices(), expected.masks.slices());
    assert_eq!(actual.thresholds, expected.thresholds);
    for position in 0..expected.unknown.len() {
        assert_eq!(actual.unknown.get(position), expected.unknown.get(position));
    }
    for position in 0..expected.neutral_operands.len() {
        assert_eq!(
            actual.neutral_operands.get(position),
            expected.neutral_operands.get(position)
        );
    }
    assert_eq!(actual.support_progress, expected.support_progress);
    assert_eq!(
        (actual.seeded, actual.founded_closed, actual.shortened),
        (false, false, false)
    );
    assert!(temporary.peak >= actual.retained_bytes());
}

#[test]
fn an_interrupted_initialization_observes_its_unpublished_capacity() {
    let mut temporary = Temporary { live: 13, peak: 13 };
    let mut work = Meter::local(1);
    let result = zeros::<u64, _>(8, &mut work, &mut temporary);
    assert!(matches!(result, Err(Failure::Stopped(Stop::WorkLimit))));
    assert_eq!(work.charged(), 1);
    assert_eq!(temporary.live, 13, "no completed payload was published");
    assert!(temporary.peak >= 13 + size_of::<Vec<u64>>() as u128 + 8 * size_of::<u64>() as u128);
}

#[test]
fn checked_temporary_addition_does_not_saturate() {
    let mut temporary = Temporary {
        live: u128::MAX,
        peak: 0,
    };
    assert_eq!(temporary.observe(1), Err(Stop::Allocation));
    assert_eq!((temporary.live, temporary.peak), (u128::MAX, 0));
}

#[test]
fn unaddressable_private_buffer_is_a_typed_allocation_failure() {
    let mut temporary = Temporary::default();
    let mut work = Meter::local(u64::MAX);
    let result = zeros::<u64, _>(usize::MAX, &mut work, &mut temporary);
    assert!(matches!(result, Err(Failure::Stopped(Stop::Allocation))));
    assert_eq!(work.charged(), 1);
    assert_eq!(temporary.live, 0);
    assert_eq!(temporary.peak, size_of::<Vec<u64>>() as u128);
}
