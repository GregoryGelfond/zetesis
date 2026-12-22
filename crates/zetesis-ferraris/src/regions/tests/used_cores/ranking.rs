//! Used verdicts and explanations do not consume split-preference counters.

use super::*;
use crate::regions::counters::Initialized;
use crate::regions::reason_hooks::{NoLog, Probe, Scope};
use crate::regions::reasons::{Decline, Refusal};
use crate::regions::{Context, Counters, Known, NarrowingState, Step, Width};
use crate::{AdmissionLimits, ExtremumCutRule, ExtremumRow, FormulaNodes, FormulaParts};
use zetesis_algebra::AnswerSetsSought;

/// The same binary disjunction is represented by either an ordinary chain or
/// a native ordinal prefix. There is exactly one guard and no equal-cut class.
pub(super) fn disjunction(ordinal: bool, negate: bool) -> (Theory, usize) {
    let mut nodes =
        FormulaNodes::new(FormulaParts::new(vec![Node::atom(0), Node::atom(1)], vec![]).unwrap());
    let root = if ordinal {
        let mut transaction = nodes.transaction();
        let range = transaction
            .push_extremum_cut_family_range(
                ExtremumRow {
                    conditions: &[0, 1],
                    ranks: &[1, 2],
                    rank_count: 4,
                },
                &[ExtremumCutRule::Prefix(3)],
                usize::MAX,
                usize::MAX,
            )
            .unwrap();
        transaction.commit();
        assert_eq!(range.len(), 1);
        range.start
    } else {
        crate::test_support::push_committed(&mut nodes, NodeView::Or(&[0, 1]))
    };
    let required = if negate {
        let no = crate::test_support::push_committed(&mut nodes, NodeView::False);
        crate::test_support::push_committed(&mut nodes, NodeView::Implies(root, no))
    } else {
        root
    };
    (
        Theory::new(
            2,
            nodes.into_parts(),
            vec![required],
            AdmissionLimits::default(),
        )
        .unwrap(),
        root,
    )
}

pub(super) fn assert_route(index: &Narrower, root: usize, ordinal: bool) {
    assert_eq!(index.chains.len(), 1);
    assert_eq!(index.chains[0].root, root);
    assert_eq!(index.chains[0].ordinal(), ordinal);
    assert_eq!(index.chains[0].leaves(&index.extrema), [0, 1]);
    assert_eq!(
        &index.atom_operands[root],
        if ordinal { &[][..] } else { &[0, 1][..] }
    );
}

fn settled(index: &Narrower, root: usize, value: bool) -> Known<u16> {
    let Width::Compact16(mut known) = index.knowledge().width else {
        panic!("the binary disjunction uses compact counters");
    };
    if !value {
        known.neutral_operands.add(0, 2);
    }
    let mut masks = known.borrow::<NoLog>();
    if value {
        masks.sure[0] = (1 << root) | 3;
        masks.atom_sure[0] = 3;
        masks.witnessed[0] = 1;
    } else {
        masks.never[0] = (1 << root) | 3;
        masks.atom_never[0] = 3;
    }
    known
}

fn poison(known: &mut Known<u16>, value: usize) {
    known.unknown = Counters::zeros(2);
    known.unknown.add(0, value);
    known.unknown.add(1, value);
}

#[test]
fn used_root_events_leave_poisoned_ranks_untouched() {
    for ordinal in [false, true] {
        let (theory, root) = disjunction(ordinal, false);
        let index = Narrower::new(&theory);
        assert_route(&index, root, ordinal);
        for value in [false, true] {
            for rank in [0, 37] {
                let mut known = settled(&index, root, value);
                poison(&mut known, rank);
                let before = known.masks.words.clone();
                let mut scratch = NarrowingScratch::default();
                scratch.common.prepare(2);
                // One node event; an ordinal root additionally searches its
                // one guard and visits that same already-known guard. The
                // removed ranking traversal used two additional visits.
                let expected = if ordinal { 3 } else { 1 };
                let mut work = Meter::local(expected);
                let mut remaining = expected;
                let mut peak = 0;
                // The settled count belongs to this replay pass.
                let mut tagged = Initialized::new(vec![1]);
                let result = NarrowingState::<_, AnswerSetsSought, _> {
                    known: known.borrow(),
                    lists: &mut scratch.common,
                    learning: &mut scratch.learning,
                    hooks: Probe {
                        scope: Scope {
                            remaining: &mut remaining,
                            byte_limit: 0,
                            peak: &mut peak,
                        },
                        initialized: &mut tagged,
                    },
                }
                .revisit(
                    Context::from(OriginalSubject::new(&theory, None)),
                    &index,
                    root,
                    value,
                    &mut work,
                );
                assert!(matches!(result, Ok(Step::Unchanged)));
                assert_eq!(known.masks.words, before);
                assert_eq!(known.neutral_operands.get(0), if value { 0 } else { 2 });
                assert_eq!((known.unknown.get(0), known.unknown.get(1)), (rank, rank));
                assert_eq!((work.charged(), remaining, peak), (expected, 0, 0));
            }
        }
    }
}

#[test]
fn ordinary_root_events_keep_their_ranking_updates() {
    for ordinal in [false, true] {
        let (theory, root) = disjunction(ordinal, false);
        let index = Narrower::new(&theory);
        assert_route(&index, root, ordinal);
        for value in [false, true] {
            let mut known = settled(&index, root, value);
            assert_eq!((known.unknown.get(0), known.unknown.get(1)), (1, 1));
            let mut scratch = NarrowingScratch::default();
            scratch.common.prepare(2);
            // Ordinary atom-operand rank writes have no separate old tariff;
            // ordinal leaf reads retain their two existing visits.
            let expected = if ordinal { 5 } else { 1 };
            let mut work = Meter::local(expected);
            let result = NarrowingState::<_, AnswerSetsSought> {
                known: known.borrow(),
                lists: &mut scratch.common,
                learning: &mut scratch.learning,
                hooks: NoLog,
            }
            .revisit(
                Context::from(OriginalSubject::new(&theory, None)),
                &index,
                root,
                value,
                &mut work,
            );
            assert!(matches!(result, Ok(Step::Unchanged)));
            assert_eq!((known.unknown.get(0), known.unknown.get(1)), (0, 0));
            assert_eq!(work.charged(), expected);
        }
    }
}

#[test]
fn refused_root_events_preserve_poisoned_ranks() {
    for ordinal in [false, true] {
        let (theory, root) = disjunction(ordinal, false);
        let index = Narrower::new(&theory);
        let required = if ordinal { 3 } else { 1 };
        for value in [false, true] {
            for allowed in 0..required {
                for stop in [Stop::WorkLimit, Stop::Cancelled, Stop::Deadline] {
                    for local in [false, true] {
                        let mut known = settled(&index, root, value);
                        poison(&mut known, 0);
                        let before = known.masks.words.clone();
                        let mut scratch = NarrowingScratch::default();
                        scratch.common.prepare(2);
                        let mut quota = SinglePermits::new(if local { 100 } else { allowed }, stop);
                        let mut work = Meter::reserved(&mut quota);
                        let initial = if local { allowed } else { 100 };
                        let mut remaining = initial;
                        let mut peak = 0;
                        let mut tagged = Initialized::new(vec![1]);
                        let result = NarrowingState::<_, AnswerSetsSought, _> {
                            known: known.borrow(),
                            lists: &mut scratch.common,
                            learning: &mut scratch.learning,
                            hooks: Probe {
                                scope: Scope {
                                    remaining: &mut remaining,
                                    byte_limit: 0,
                                    peak: &mut peak,
                                },
                                initialized: &mut tagged,
                            },
                        }
                        .revisit(
                            Context::from(OriginalSubject::new(&theory, None)),
                            &index,
                            root,
                            value,
                            &mut work,
                        );
                        let expected = if local {
                            Refusal::Declined(Decline::Work)
                        } else {
                            Refusal::Global(Failure::Refused(stop))
                        };
                        assert!(matches!(result, Err(ref refusal) if *refusal == expected));
                        work.refund();
                        assert_eq!((work.charged(), remaining), (allowed, initial - allowed));
                        assert_eq!(known.masks.words, before);
                        assert_eq!((known.unknown.get(0), known.unknown.get(1)), (0, 0));
                        assert_eq!(peak, 0);
                    }
                }
            }
        }
    }
}

fn captured(ordinal: bool, value: bool, rank: usize) -> (Vec<Deduction>, [u64; 7]) {
    let (theory, root) = disjunction(ordinal, value);
    let index = Narrower::new(&theory);
    assert_route(&index, root, ordinal);
    for mask in 0..4 {
        assert_eq!(
            model(&theory, mask),
            if value { mask == 0 } else { mask != 0 }
        );
    }
    let off = LearningOwner::theory(&theory, limits(ConflictCore::Off));
    let mut input = region(2, &[(0, value), (1, value)]);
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
    poison(known, rank);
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
    assert_eq!(
        (trace.cheap_contradictions, trace.logged_contradictions),
        (1, 1)
    );
    assert_eq!(trace.logs_installed, 1);
    assert_eq!(statistics.conflict_explanations.certified, 1);
    assert_eq!(statistics.conflict_explanations.declined, 0);
    assert_eq!(scratch.learned_rows(), 1);
    assert_eq!((known.unknown.get(0), known.unknown.get(1)), (rank, rank));
    assert_eq!(trace.work.iter().sum::<u64>(), work.charged());
    if !value {
        // Both false inputs are necessary to contradict the required Or.
        essential_row(&mut scratch, 2, &[(0, false), (1, false)]);
    }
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
fn complete_used_rows_do_not_depend_on_abandoned_ranks() {
    for ordinal in [false, true] {
        for value in [false, true] {
            assert_eq!(captured(ordinal, value, 0), captured(ordinal, value, 37));
        }
    }
}
