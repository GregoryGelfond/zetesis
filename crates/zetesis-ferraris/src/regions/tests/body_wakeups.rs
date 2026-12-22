//! Failed bodies wake support from their node events, before support quiescence.

use crate::test_support::theory;
use zetesis_algebra::{Cancellation, Stop};

use crate::{
    EvaluationLimits, EvaluationWorkspace, FrozenSubject, Interpretation, Knowledge, Narrower,
    Narrowing, NarrowingScratch, Node, OriginalSubject, PartialInterpretation, Producers,
    RegionLimits, Theory,
};

use super::super::{Context, Meter, NarrowingState, Step};

fn prepare(theory: &Theory) -> (Narrower, Producers) {
    let producers =
        super::super::producers(theory, RegionLimits::default(), &Cancellation::default())
            .unwrap()
            .producers
            .expect("the fixture belongs to the support fragment");
    (Narrower::new(theory), producers)
}

/// {a}; {b}; h <- not a; k <- not a, with two distinct nodes for a and
/// two distinct negative bodies supplying k. One body is also shared by h.
fn aliased_bodies() -> Theory {
    theory(
        4,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::atom(3),
            Node::atom(0),
            Node::falsum(),
            Node::implies(0, 5),
            Node::implies(4, 5),
            Node::implies(6, 1),
            Node::implies(6, 2),
            Node::implies(7, 2),
            Node::or_pair([0, 6]),
            Node::implies(3, 5),
            Node::or_pair([3, 12]),
        ],
        vec![8, 9, 10, 11, 13],
    )
}

fn close(
    theory: &Theory,
    index: &Narrower,
    producers: &Producers,
    region: &mut PartialInterpretation,
    knowledge: &mut Knowledge,
    scratch: &mut NarrowingScratch,
) {
    assert!(matches!(
        index
            .narrow_known(
                OriginalSubject::new(theory, Some(producers)),
                region,
                knowledge,
                scratch,
                RegionLimits::default(),
                &Cancellation::default(),
            )
            .result
            .unwrap(),
        Narrowing::Fixed { .. }
    ));
    assert_eq!(scratch.common.nodes, [] as [(usize, bool); 0]);
    assert_eq!(scratch.common.heads, [] as [usize; 0]);
    assert!(scratch.common.pending.iter().all(|word| *word == 0));
}

/// Live counters and all truth/ranking state agree. Retired neutral counters
/// may differ because inherited and fresh closures encounter a witness at
/// different positions. Both must retain the same absorbing root and witness;
/// neither retired prefix may claim that every operand was neutral.
fn same_knowledge<C: zetesis_algebra::Class>(
    index: &Narrower,
    left: &Knowledge<C>,
    right: &Knowledge<C>,
) {
    let (left, right) = (super::compact(left), super::compact(right));
    assert_eq!(left.masks.slices(), right.masks.slices());
    assert_eq!(left.neutral_operands.len(), right.neutral_operands.len());
    assert_eq!(left.neutral_operands.len(), index.chains.len());
    for (position, chain) in index.chains.iter().enumerate() {
        if super::super::bit(left.masks.slices()[5], position) {
            let polarity = usize::from(!chain.disjunction);
            assert!(super::super::bit(left.masks.slices()[polarity], chain.root));
            assert!(left.neutral_operands.get(position) < chain.leaves(&index.extrema).len());
            assert!(right.neutral_operands.get(position) < chain.leaves(&index.extrema).len());
        } else {
            assert_eq!(
                left.neutral_operands.get(position),
                right.neutral_operands.get(position)
            );
        }
    }
    assert_eq!(left.unknown.len(), right.unknown.len());
    assert!((0..left.unknown.len()).all(|at| left.unknown.get(at) == right.unknown.get(at)));
    assert_eq!(left.seeded, right.seeded);
}

#[test]
fn a_false_body_event_owns_its_support_wakeup() {
    // {a}; h <- not a; k <- not a. The shared body is node 4.
    let theory = theory(
        3,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::falsum(),
            Node::implies(0, 3),
            Node::implies(4, 1),
            Node::implies(4, 2),
            Node::or_pair([0, 4]),
        ],
        vec![5, 6, 7],
    );
    let (index, producers) = prepare(&theory);
    let subject = Context::from(OriginalSubject::new(&theory, Some(&producers)));
    let mut knowledge = index.knowledge();
    let mut lists = NarrowingScratch::default();
    lists.common.prepare(3);
    let mut closure = NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
        hooks: crate::regions::reason_hooks::NoLog,
        known: super::compact_mut(&mut knowledge),
        lists: &mut lists.common,
        learning: &mut lists.learning,
    };
    let mut work = Meter::local(u64::MAX);
    assert!(matches!(closure.never(3), Step::Changed));
    while let Some((node, value)) = closure.lists.nodes.pop() {
        closure
            .revisit(subject, &index, node, value, &mut work)
            .map_err(zetesis_algebra::Failure::into_stop)
            .unwrap();
    }
    assert!(matches!(
        closure
            .atom(&index, Some(&producers), None, 0, true, &mut work)
            .unwrap(),
        Step::Changed
    ));
    assert_eq!(closure.lists.nodes.pop(), Some((0, true)));
    closure
        .revisit(subject, &index, 0, true, &mut work)
        .map_err(zetesis_algebra::Failure::into_stop)
        .unwrap();
    // Parent teaching has already learned the body's falsity, but neither
    // dependent head is scheduled until its queued false event runs.
    assert!(closure.lists.nodes.contains(&(4, false)));
    assert!(!closure.lists.heads.contains(&1));
    assert!(!closure.lists.heads.contains(&2));
    while let Some((node, value)) = closure.lists.nodes.pop() {
        closure
            .revisit(subject, &index, node, value, &mut work)
            .map_err(zetesis_algebra::Failure::into_stop)
            .unwrap();
    }
    assert!(closure.lists.heads.contains(&1));
    assert!(closure.lists.heads.contains(&2));
    while closure.lists.next_recheck().is_some() {}
    // Repeated parent teaching cannot reschedule an unchanged failed body.
    for _ in 0..2 {
        closure
            .teach_operands(subject, &index, 4, &mut work)
            .map_err(zetesis_algebra::Failure::into_stop)
            .unwrap();
        assert_eq!(closure.lists.heads, [] as [usize; 0]);
    }
    assert!(matches!(closure.never(4), Step::Unchanged));
    assert_eq!(closure.lists.nodes, [] as [(usize, bool); 0]);
}

/// A closed parent's private state and a fresh state must give the same
/// complete region and knowledge for both children of the next split.
fn compare_children<C: zetesis_algebra::Class>(
    index: &Narrower,
    mut parent: PartialInterpretation,
    atom: usize,
    mut finish: impl FnMut(&mut PartialInterpretation, &mut Knowledge<C>),
    check: impl Fn(&PartialInterpretation, bool),
) {
    let mut inherited = index.class_knowledge::<C>();
    finish(&mut parent, &mut inherited);
    assert!(parent.is_undefined(atom));
    for held in [false, true] {
        let mut child = parent.clone();
        if held {
            child.assign(atom, true);
        } else {
            child.assign(atom, false);
        }
        let mut fresh = child.clone();
        let mut known = inherited.clone();
        let mut fresh_known = index.class_knowledge::<C>();
        finish(&mut child, &mut known);
        finish(&mut fresh, &mut fresh_known);
        check(&child, held);
        assert_eq!(child, fresh);
        same_knowledge(index, &known, &fresh_known);
    }
}

#[test]
fn shared_aliased_bodies_preserve_inherited_closure() {
    let theory = aliased_bodies();
    let (index, producers) = prepare(&theory);
    let mut scratch = NarrowingScratch::default();
    compare_children(
        &index,
        PartialInterpretation::new(4),
        0,
        |region, known| close(&theory, &index, &producers, region, known, &mut scratch),
        |region, held| {
            assert_eq!(region.value(1), Some(!held));
            assert_eq!(region.value(2), Some(!held));
        },
    );
}

#[test]
fn inherited_failed_bodies_need_no_replayed_event() {
    let theory = aliased_bodies();
    let (index, producers) = prepare(&theory);
    let mut parent = PartialInterpretation::new(4);
    parent.assign(0, true);
    let mut scratch = NarrowingScratch::default();
    compare_children(
        &index,
        parent,
        3,
        |region, known| close(&theory, &index, &producers, region, known, &mut scratch),
        |region, _| {
            assert_eq!(region.value(1), Some(false));
            assert_eq!(region.value(2), Some(false));
        },
    );
}

#[test]
fn body_failure_combines_with_competing_head_support() {
    // a or b; a <- not c; {b}; {c}. Held b removes the ordinary
    // disjunctive support for a; whether c holds decides its remaining body.
    let theory = theory(
        3,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::falsum(),
            Node::implies(2, 3),
            Node::or_pair([0, 1]),
            Node::implies(4, 0),
            Node::implies(1, 3),
            Node::or_pair([1, 7]),
            Node::or_pair([2, 4]),
        ],
        vec![5, 6, 8, 9],
    );
    let (index, producers) = prepare(&theory);
    let mut parent = PartialInterpretation::new(3);
    parent.assign(1, true);
    let mut scratch = NarrowingScratch::default();
    compare_children(
        &index,
        parent,
        2,
        |region, known| close(&theory, &index, &producers, region, known, &mut scratch),
        |region, held| assert_eq!(region.value(0), Some(!held)),
    );
}

#[test]
fn frozen_failed_bodies_do_not_apply_original_support() {
    let theory = aliased_bodies();
    let candidate = Interpretation::new(&theory, [0, 1, 2, 3]).unwrap();
    let cancellation = Cancellation::default();
    let mut workspace = EvaluationWorkspace::default();
    let evaluated = workspace
        .evaluate(&candidate, EvaluationLimits::default(), &cancellation)
        .result
        .unwrap();
    assert!(evaluated.is_model());
    let index = Narrower::new(&theory);
    let mut scratch = NarrowingScratch::default();
    compare_children(
        &index,
        PartialInterpretation::new(4),
        1,
        |region, known| {
            assert!(matches!(
                index
                    .narrow_frozen_known(
                        FrozenSubject::new(&theory, evaluated.truth()),
                        region,
                        known,
                        &mut scratch,
                        RegionLimits::default(),
                        &cancellation,
                    )
                    .result
                    .unwrap(),
                Narrowing::Fixed { .. }
            ));
            assert_eq!(scratch.common.nodes, [] as [(usize, bool); 0]);
            assert_eq!(scratch.common.heads, [] as [usize; 0]);
        },
        |region, _| assert!(region.is_undefined(2)),
    );
}

struct Quota {
    remaining: u64,
    failure: Stop,
    spent: u64,
}

impl zetesis_algebra::Quota for Quota {
    type Error = Stop;
    fn reserve(&mut self, _wanted: u64) -> Result<u64, Stop> {
        if self.remaining == 0 {
            return Err(self.failure);
        }
        self.remaining -= 1;
        self.spent += 1;
        Ok(1)
    }

    fn refund(&mut self, unspent: u64) {
        self.spent -= unspent;
    }
}

#[test]
fn refused_body_propagation_keeps_exact_work_receipts() {
    let theory = aliased_bodies();
    let (index, producers) = prepare(&theory);
    // Compare every refusal against the same cold classification premise as
    // the complete baseline, even after a retry populates its own cache.
    let cold_producers = producers.clone();
    let mut input = PartialInterpretation::new(4);
    input.assign(0, true);
    let mut expected = input.clone();
    let mut expected_known = index.knowledge();
    let mut scratch = NarrowingScratch::default();
    let attempt = index.narrow_known(
        OriginalSubject::new(&theory, Some(&producers)),
        &mut expected,
        &mut expected_known,
        &mut scratch,
        RegionLimits::default(),
        &Cancellation::default(),
    );
    attempt.result.unwrap();
    let statistics = attempt.statistics;
    assert_eq!(expected.value(1), Some(false));
    for failure in [Stop::WorkLimit, Stop::Cancelled, Stop::Deadline] {
        for limit in 0..statistics.work {
            let producers = cold_producers.clone();
            let mut region = input.clone();
            let mut known = index.knowledge();
            let mut quota = Quota {
                remaining: limit,
                failure,
                spent: 0,
            };
            let attempt = crate::test_support::stop_narrowing(&index.narrow_known_reserved(
                OriginalSubject::new(&theory, Some(&producers)),
                &mut region,
                &mut known,
                &mut scratch,
                &Cancellation::default(),
                &mut zetesis_algebra::Meter::reserved(&mut quota),
            ));
            assert_eq!(attempt.result, Err(failure));
            assert_eq!(attempt.statistics.work, limit);
            assert_eq!(quota.spent, limit);
            // Discard partial knowledge/region; reused scratch must not leak
            // a delayed wakeup into the next complete invocation.
            let mut retry = input.clone();
            let mut retry_known = index.knowledge();
            close(
                &theory,
                &index,
                &producers,
                &mut retry,
                &mut retry_known,
                &mut scratch,
            );
            assert_eq!(retry, expected);
            same_knowledge(&index, &retry_known, &expected_known);
        }
    }
}
