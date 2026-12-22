//! Used replays read neutral counts through first-touch tags, never from the
//! cells an ordinary narrowing abandoned.

use super::ranking::{assert_route, disjunction};
use super::*;
use crate::regions::Width;

/// Capture one Used row for the required binary disjunction (or its
/// negation) after every neutral count cell was set to `stale`. The asserted
/// root is read downward before any operand event of the replay.
fn captured(ordinal: bool, negate: bool, stale: usize) -> (Vec<Deduction>, [u64; 7]) {
    let (theory, root) = disjunction(ordinal, negate);
    let index = Narrower::new(&theory);
    assert_route(&index, root, ordinal);
    let off = LearningOwner::theory(&theory, limits(ConflictCore::Off));
    let mut input = region(2, &[(0, negate), (1, negate)]);
    let mut knowledge = index.knowledge();
    let mut scratch = NarrowingScratch::default();
    let attempt = index.narrow_known(
        OriginalSubject::carrier(&off, None),
        &mut input,
        &mut knowledge,
        &mut scratch,
        RegionLimits::default(),
        &Cancellation::default(),
    );
    assert_eq!(attempt.result.unwrap(), Narrowing::Inconsistent);
    let owner = LearningOwner::theory(&theory, limits(ConflictCore::Used));
    scratch.learning.current().prepare(&owner);
    let Width::Compact16(known) = &mut knowledge.width else {
        panic!("compact fixture");
    };
    known.neutral_operands = crate::regions::Counters::zeros(1);
    known.neutral_operands.add(0, stale);
    crate::regions::used_capture::take_trace();
    let mut statistics = NarrowingStatistics::default();
    let mut work = Meter::local(u64::MAX);
    index
        .capture_used(
            &theory,
            &input,
            known,
            &mut scratch,
            &mut work,
            &mut statistics,
        )
        .unwrap();
    let trace = crate::regions::used_capture::take_trace();
    assert_eq!(statistics.conflict_explanations.certified, 1);
    assert_eq!(trace.work.iter().sum::<u64>(), work.charged());
    let mut deductions = Vec::new();
    for first in [None, Some(false), Some(true)] {
        for second in [None, Some(false), Some(true)] {
            let decisions: Vec<_> = [first, second]
                .into_iter()
                .enumerate()
                .filter_map(|(atom, value)| value.map(|value| (atom, value)))
                .collect();
            let query = region(2, &decisions);
            let (held, cut) = query.decision_words();
            deductions.push(
                scratch
                    .learning
                    .current()
                    .deduction(0, held, cut, &mut work)
                    .unwrap(),
            );
        }
    }
    (deductions, trace.work)
}

#[test]
fn complete_used_rows_do_not_depend_on_abandoned_neutral_cells() {
    // A stale count of one would complete the two-operand chain's unit rule
    // at the root's own event; two would decide the chain from its count.
    for ordinal in [false, true] {
        for negate in [false, true] {
            let fresh = captured(ordinal, negate, 0);
            assert_eq!(captured(ordinal, negate, 1), fresh);
            assert_eq!(captured(ordinal, negate, 2), fresh);
        }
    }
}
