//! Refutation needs only the prefix that establishes a contradiction.

use crate::test_support::SinglePermits;
use zetesis_algebra::{Cancellation, Stop};

use crate::{
    AdmissionLimits, FormulaParts, Narrower, Node, OperandSpan, OriginalSubject,
    PartialInterpretation, RegionLimits, Theory,
};

use super::super::{Context, Meter, NarrowingScratch, NarrowingState, Step, producers};
use super::compact_mut;

fn chain(disjunction: bool, atoms: usize) -> Theory {
    let operands = OperandSpan {
        start: 0,
        length: atoms,
    };
    let mut nodes: Vec<_> = (0..atoms).map(Node::atom).collect();
    nodes.push(if disjunction {
        Node::or_span(operands)
    } else {
        Node::and_span(operands)
    });
    Theory::new(
        atoms,
        FormulaParts::new(nodes, (0..atoms).collect()).unwrap(),
        vec![atoms],
        AdmissionLimits::default(),
    )
    .unwrap()
}

#[test]
fn chain_refutation_visits_only_its_prefix() {
    for disjunction in [false, true] {
        let theory = chain(disjunction, 9);
        let index = Narrower::new(&theory);
        for conflict in [0, 4, 8] {
            let needed = u64::try_from(conflict + 1).unwrap();
            for failure in [Stop::WorkLimit, Stop::Cancelled, Stop::Deadline] {
                for limit in [needed - 1, needed] {
                    let mut knowledge = index.knowledge();
                    let mut known = compact_mut(&mut knowledge);
                    // These bits are known before their events update the
                    // counters. Teaching the root conflicts at this operand.
                    if disjunction {
                        known.never[0] |= 1 << 9;
                        known.sure[0] |= 1 << conflict;
                    } else {
                        known.sure[0] |= 1 << 9;
                        known.never[0] |= 1 << conflict;
                    }
                    let mut scratch = NarrowingScratch::default();
                    scratch.common.prepare(9);
                    let mut quota = SinglePermits::new(limit, failure);
                    let mut work = Meter::reserved(&mut quota);
                    let result = NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
                        hooks: crate::regions::reason_hooks::NoLog,
                        known: compact_mut(&mut knowledge),
                        lists: &mut scratch.common,
                        learning: &mut scratch.learning,
                    }
                    .teach_chain(&index, 0, &mut work)
                    .map_err(zetesis_algebra::Failure::into_stop);
                    work.refund();
                    assert_eq!(work.charged(), limit);
                    if limit < needed {
                        assert!(result == Err(failure));
                    } else {
                        assert!(result == Ok(Step::Contradiction));
                    }
                    // No event from the unread tail may survive the shortcut.
                    assert_eq!(
                        scratch.common.nodes,
                        (0..conflict)
                            .map(|operand| (operand, !disjunction))
                            .collect::<Vec<_>>()
                    );
                }
            }
        }
    }
}

#[test]
fn parent_refutation_visits_only_its_prefix() {
    let mut nodes: Vec<_> = (0..9).map(Node::atom).collect();
    nodes.extend((1..9).map(|atom| Node::implies(0, atom)));
    let theory = Theory::new(
        9,
        FormulaParts::new(nodes, vec![]).unwrap(),
        (9..17).collect(),
        AdmissionLimits::default(),
    )
    .unwrap();
    let index = Narrower::new(&theory);
    let subject = Context::from(OriginalSubject::new(&theory, None));
    for failure in [Stop::WorkLimit, Stop::Cancelled, Stop::Deadline] {
        for limit in 0..=2 {
            let mut knowledge = index.knowledge();
            let mut known = compact_mut(&mut knowledge);
            known.sure[0] |= 1;
            known.never[0] |= 1 << 1;
            for parent in 9..17 {
                known.sure[0] |= 1 << parent;
            }
            let mut scratch = NarrowingScratch::default();
            scratch.common.prepare(9);
            let mut quota = SinglePermits::new(limit, failure);
            let mut work = Meter::reserved(&mut quota);
            let result = NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
                hooks: crate::regions::reason_hooks::NoLog,
                known: compact_mut(&mut knowledge),
                lists: &mut scratch.common,
                learning: &mut scratch.learning,
            }
            .revisit(subject, &index, 0, true, &mut work)
            .map_err(zetesis_algebra::Failure::into_stop);
            work.refund();
            assert_eq!(work.charged(), limit);
            if limit < 2 {
                assert!(result == Err(failure));
            } else {
                assert!(result == Ok(Step::Contradiction));
            }
            // The first parent conflicts; none of its siblings can force its
            // consequent after that refutation, even with a fresh work permit.
            let known = compact_mut(&mut knowledge);
            assert!((2..9).all(|atom| !known.sure.contains(atom)));
            assert_eq!(scratch.common.nodes, [] as [(usize, bool); 0]);
        }
    }
}

#[test]
fn downward_refutation_omits_support_wakeups() {
    let theory = Theory::new(
        3,
        FormulaParts::new(
            vec![
                Node::atom(0),
                Node::atom(1),
                Node::atom(2),
                Node::or_pair([0, 1]),
                Node::implies(3, 2),
            ],
            vec![],
        )
        .unwrap(),
        vec![4],
        AdmissionLimits::default(),
    )
    .unwrap();
    let index = Narrower::new(&theory);
    let producers = producers(&theory, RegionLimits::default(), &Cancellation::default())
        .unwrap()
        .producers
        .unwrap();
    let mut knowledge = index.knowledge();
    let mut known = compact_mut(&mut knowledge);
    known.sure[0] |= 1;
    known.never[0] |= 1 << 3;
    let mut scratch = NarrowingScratch::default();
    scratch.common.prepare(3);
    let mut work = Meter::local(u64::MAX);
    let result = NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
        hooks: crate::regions::reason_hooks::NoLog,
        known: compact_mut(&mut knowledge),
        lists: &mut scratch.common,
        learning: &mut scratch.learning,
    }
    .revisit(
        Context::from(OriginalSubject::new(&theory, Some(&producers))),
        &index,
        3,
        false,
        &mut work,
    )
    .map_err(zetesis_algebra::Failure::into_stop);
    assert!(result == Ok(Step::Contradiction));
    assert_eq!(work.charged(), 2);
    assert_eq!(scratch.common.heads, [] as [usize; 0]);
    assert!(scratch.common.pending.iter().all(|word| *word == 0));
}

#[test]
fn early_refutation_leaves_no_scratch_authority() {
    let theory = chain(false, 9);
    let index = Narrower::new(&theory);
    let mut knowledge = index.knowledge();
    let mut known = compact_mut(&mut knowledge);
    known.sure[0] |= 1 << 9;
    known.never[0] |= 1 << 4;
    let mut scratch = NarrowingScratch::default();
    scratch.common.prepare(9);
    let result = NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
        hooks: crate::regions::reason_hooks::NoLog,
        known: compact_mut(&mut knowledge),
        lists: &mut scratch.common,
        learning: &mut scratch.learning,
    }
    .teach_chain(&index, 0, &mut Meter::local(u64::MAX))
    .map_err(zetesis_algebra::Failure::into_stop);
    assert!(result == Ok(Step::Contradiction));
    assert_eq!(scratch.common.nodes.len(), 4);
    let close = |scratch: &mut NarrowingScratch| {
        let mut region = PartialInterpretation::new(9);
        let result = index.narrow_known(
            OriginalSubject::new(&theory, None),
            &mut region,
            &mut index.knowledge(),
            scratch,
            RegionLimits::default(),
            &Cancellation::default(),
        );
        let result = (result.result.unwrap(), result.statistics, result.preferred);
        (result, region)
    };
    let reused = close(&mut scratch);
    assert_eq!(reused, close(&mut NarrowingScratch::default()));
    assert_eq!(reused.1.open().count(), 0);
}

#[test]
fn atom_refutation_stops_before_later_occurrences() {
    let theory = Theory::new(
        1,
        FormulaParts::new(vec![Node::atom(0); 3], vec![]).unwrap(),
        vec![2],
        AdmissionLimits::default(),
    )
    .unwrap();
    let index = Narrower::new(&theory);
    let producers = producers(&theory, RegionLimits::default(), &Cancellation::default())
        .unwrap()
        .producers
        .unwrap();
    let mut knowledge = index.knowledge();
    compact_mut(&mut knowledge).never[0] |= 1 << 1;
    let mut scratch = NarrowingScratch::default();
    scratch.common.prepare(1);
    let result = NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
        hooks: crate::regions::reason_hooks::NoLog,
        known: compact_mut(&mut knowledge),
        lists: &mut scratch.common,
        learning: &mut scratch.learning,
    }
    .atom(
        &index,
        Some(&producers),
        None,
        0,
        true,
        &mut Meter::local(0),
    )
    .unwrap();
    assert!(result == Step::Contradiction);
    assert_eq!(scratch.common.nodes, [(0, true)]);
    assert_eq!(scratch.common.heads, [] as [usize; 0]);
    assert!(!compact_mut(&mut knowledge).sure.contains(2));
}

#[test]
fn root_refutation_stops_seeding() {
    let theory = Theory::new(
        1,
        FormulaParts::new(vec![Node::falsum(), Node::atom(0)], vec![]).unwrap(),
        vec![0, 1],
        AdmissionLimits::default(),
    )
    .unwrap();
    let index = Narrower::new(&theory);
    let producers = producers(&theory, RegionLimits::default(), &Cancellation::default())
        .unwrap()
        .producers
        .unwrap();
    let mut knowledge = index.knowledge();
    let mut scratch = NarrowingScratch::default();
    let attempt = index.narrow_known(
        OriginalSubject::new(&theory, Some(&producers)),
        &mut PartialInterpretation::new(1),
        &mut knowledge,
        &mut scratch,
        RegionLimits::default(),
        &Cancellation::default(),
    );
    let result = attempt.result.unwrap();
    let receipt = attempt.statistics;
    assert_eq!(result, crate::Narrowing::Inconsistent);
    assert_eq!(receipt.work, 0);
    assert_eq!(scratch.common.nodes, [(0, false)]);
    assert_eq!(scratch.common.heads, [] as [usize; 0]);
    assert!(!compact_mut(&mut knowledge).sure.contains(1));
}

#[test]
fn decision_refutation_restores_unadvanced_seen_storage() {
    let theory = Theory::new(
        2,
        FormulaParts::new(vec![Node::atom(0), Node::atom(1)], vec![]).unwrap(),
        vec![0],
        AdmissionLimits::default(),
    )
    .unwrap();
    let index = Narrower::new(&theory);
    let mut knowledge = index.knowledge();
    let mut region = PartialInterpretation::new(2);
    assert!(region.assign(0, false));
    assert!(region.assign(1, true));
    let result = index
        .narrow_known(
            OriginalSubject::new(&theory, None),
            &mut region,
            &mut knowledge,
            &mut NarrowingScratch::default(),
            RegionLimits::default(),
            &Cancellation::default(),
        )
        .result
        .unwrap();
    assert_eq!(result, crate::Narrowing::Inconsistent);
    let known = compact_mut(&mut knowledge);
    assert_eq!(&*known.seen, &[0]);
    assert!(!known.atom_sure.contains(1));
}
