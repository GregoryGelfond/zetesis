//! Residual arithmetic preserves compatible models and consumes only closed sums.

use crate::regions::{Meter, NarrowingState, NarrowingStatistics, Step, Width};
use crate::test_support::{Allowance, close};
use crate::{
    AdmissionLimits, EvaluationLimits, EvaluationWorkspace, FormulaNodes, FormulaParts,
    FrozenSubject, Interpretation, Limits, Narrower, Narrowing, NarrowingScratch, Node, NodeView,
    OriginalSubject, PartialInterpretation, RegionLimits, Theory, models,
};
use zetesis_algebra::{Cancellation, Stop};

use super::{gcd, misses};

fn interval(atoms: usize, terms: &[(usize, u64)], bounds: [i128; 2]) -> Theory {
    let mut nodes =
        FormulaNodes::new(FormulaParts::new((0..atoms).map(Node::atom).collect(), vec![]).unwrap());
    let (conditions, weights): (Vec<_>, Vec<_>) = terms.iter().copied().unzip();
    let guards = nodes
        .push_threshold_family(&conditions, &weights, &bounds, usize::MAX, usize::MAX)
        .unwrap();
    let mut append = nodes.transaction();
    let falsum = append
        .push(NodeView::False, usize::MAX, usize::MAX)
        .unwrap();
    let upper = append
        .push(NodeView::Implies(guards[1], falsum), usize::MAX, usize::MAX)
        .unwrap();
    append.commit();
    Theory::new(
        atoms,
        nodes.into_parts(),
        vec![guards[0], upper],
        AdmissionLimits::default(),
    )
    .unwrap()
}

fn grouped() -> Theory {
    let terms: Vec<_> = (0..8)
        .flat_map(|condition| [(condition, 2), (condition, 3)])
        .collect();
    interval(8, &terms, [17, 18])
}

fn residual() -> Theory {
    let terms: Vec<_> = std::iter::once((0, 1))
        .chain((1..=32).map(|condition| (condition, 6)))
        .chain((33..=64).map(|condition| (condition, 10)))
        .collect();
    interval(65, &terms, [17, 18])
}

#[test]
fn grouped_divisibility_refutes_beyond_intervals() {
    let theory = grouped();
    let index = Narrower::new(&theory);
    // Eight coefficients of 5: total 40, forcing cutoffs 23 and 18. Neither
    // interval nor a single coefficient establishes the missing value 17.
    assert_eq!(index.thresholds.rows[0].terms.len(), 8);
    assert!(
        index.thresholds.rows[0]
            .terms
            .iter()
            .all(|&(_, weight)| weight == 5)
    );
    assert!(!index.thresholds.has_relations());
    let mut scratch = NarrowingScratch::default();
    let result = close(
        &theory,
        &index,
        &mut PartialInterpretation::new(8),
        &mut index.knowledge(),
        &mut scratch,
    );
    assert_eq!(result.0, Narrowing::Inconsistent);
    assert_eq!(scratch.common.threshold_rows.capacity(), 0);
    assert!(scratch.common.residual_rows.capacity() >= 1);
}

#[test]
fn completed_residue_reuses_its_last_interval_check() {
    let theory = grouped();
    let index = Narrower::new(&theory);
    let mut knowledge = index.knowledge();
    assert_eq!(
        close(
            &theory,
            &index,
            &mut PartialInterpretation::new(8),
            &mut knowledge,
            &mut NarrowingScratch::default(),
        )
        .0,
        Narrowing::Inconsistent
    );
    let Width::Compact16(known) = &mut knowledge.width else {
        panic!("the small residual fixture uses compact counters");
    };
    // Mandatory propagation is closed and leaves all eight conditions open.
    // Their grouped weights are all 5, and the required value is 17. The row
    // tick, eight coefficient reads and one distinct progression test suffice;
    // equal gcd operands need no Euclidean remainder step. Rechecking that
    // final progression would exhaust this allowance rather than refute.
    let mut work = Meter::local(10);
    let mut closure = NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
        hooks: crate::regions::reason_hooks::NoLog,
        known: known.borrow(),
        lists: &mut crate::regions::CommonScratch::default(),
        learning: &mut crate::regions::LearningScratch::default(),
    };
    assert!(
        (0..8).all(|condition| !closure.known.sure.contains(condition)
            && !closure.known.never.contains(condition))
    );
    let outcome = closure
        .threshold_residual_check(&index, 0, &mut work)
        .map_err(zetesis_algebra::Failure::into_stop);
    assert!(matches!(outcome, Ok(Step::Contradiction)));
    assert_eq!(work.charged(), 10);
}

#[test]
fn condition_changes_recheck_inherited_residues() {
    let terms: Vec<_> = [(0, 1), (1, 1)]
        .into_iter()
        .chain((2..=33).map(|atom| (atom, 6)))
        .chain((34..=65).map(|atom| (atom, 10)))
        .collect();
    let theory = interval(66, &terms, [17, 18]);
    let index = Narrower::new(&theory);
    let mut scratch = NarrowingScratch::default();
    let mut parent = index.knowledge();
    let mut root = PartialInterpretation::new(66);
    assert_ne!(
        close(&theory, &index, &mut root, &mut parent, &mut scratch).0,
        Narrowing::Inconsistent
    );
    assert!((0..66).all(|atom| root.is_undefined(atom)));
    // Two unit conditions admit either parity. Cutting one and deciding the
    // other changes no guard truth, but cutting both leaves only even sums.
    for value in [false, true, false] {
        let mut child = root.clone();
        assert!(child.assign(1, false));
        if value {
            assert!(child.assign(0, true));
        } else {
            assert!(child.assign(0, false));
        }
        let mut inherited = parent.clone();
        let mut fresh_region = child.clone();
        let inherited_result = close(&theory, &index, &mut child, &mut inherited, &mut scratch).0;
        let fresh_result = close(
            &theory,
            &index,
            &mut fresh_region,
            &mut index.knowledge(),
            &mut NarrowingScratch::default(),
        )
        .0;
        assert_eq!(inherited_result == Narrowing::Inconsistent, !value);
        assert_eq!(fresh_result == Narrowing::Inconsistent, !value);
    }
}

#[test]
fn gcd_one_does_not_claim_attainability() {
    let terms = [(0, 6), (1, 10), (2, 15), (3, 7)];
    let theory = interval(4, &terms, [18, 19]);
    let index = Narrower::new(&theory);
    let mut knowledge = index.knowledge();
    let Width::Compact16(known) = &mut knowledge.width else {
        unreachable!()
    };
    // Neither interval nor single-coefficient propagation decides a condition.
    // Isolate the lattice check: a later possible-sum reduction may refute.
    known.thresholds[0].lower = 18;
    known.thresholds[0].upper = Some(19);
    assert!(matches!(
        NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
            hooks: crate::regions::reason_hooks::NoLog,
            known: known.borrow(),
            lists: &mut crate::regions::CommonScratch::default(),
            learning: &mut crate::regions::LearningScratch::default(),
        }
        .threshold_residual(&index, 0, &mut Meter::local(u64::MAX))
        .map_err(zetesis_algebra::Failure::into_stop),
        Ok(Step::Unchanged)
    ));
    // No subset makes 18; every complement gcd is one, so this hole remains.
    assert!((0..16).all(|mask| {
        terms
            .iter()
            .filter(|&&(atom, _)| mask & (1 << atom) != 0)
            .map(|&(_, weight)| weight)
            .sum::<u64>()
            != 18
    }));
}

fn partial(mut code: usize, atoms: usize) -> PartialInterpretation {
    let mut region = PartialInterpretation::new(atoms);
    for atom in 0..atoms {
        match code % 3 {
            1 => assert!(region.assign(atom, true)),
            2 => assert!(region.assign(atom, false)),
            _ => {}
        }
        code /= 3;
    }
    region
}

fn agrees(region: &PartialInterpretation, mask: usize, atoms: usize) -> bool {
    (0..atoms).all(|atom| {
        region
            .value(atom)
            .is_none_or(|value| value == (mask & (1 << atom) != 0))
    })
}

#[test]
fn every_small_satisfying_extension_is_preserved() {
    let cancellation = Cancellation::default();
    for terms in [
        vec![(0, 1), (1, 2), (2, 3), (3, 4)],
        vec![(0, 2), (1, 4), (2, 6), (3, 8)],
        vec![(0, 2), (0, 3), (1, 2), (1, 3), (2, 5), (3, 5)],
        vec![(0, 0), (1, 0), (2, 0), (3, 0)],
    ] {
        for target in [0, 1, 3, 5, 7, 9, 11, 17, 20, 21] {
            let theory = interval(4, &terms, [target, target + 1]);
            let index = Narrower::new(&theory);
            let expected: Vec<_> = (0..16)
                .filter(|&mask| {
                    let sum: i128 = terms
                        .iter()
                        .filter(|&&(atom, _)| mask & (1 << atom) != 0)
                        .map(|&(_, weight)| i128::from(weight))
                        .sum();
                    let candidate =
                        Interpretation::new(&theory, (0..4).filter(|atom| mask & (1 << atom) != 0))
                            .unwrap();
                    assert_eq!(
                        models(&theory, &candidate, Limits::default(), &cancellation).unwrap(),
                        sum == target
                    );
                    sum == target
                })
                .collect();
            let mut scratch = NarrowingScratch::default();
            for code in 0..81 {
                let before = partial(code, 4);
                let mut after = before.clone();
                let outcome = close(
                    &theory,
                    &index,
                    &mut after,
                    &mut index.knowledge(),
                    &mut scratch,
                )
                .0;
                for &mask in &expected {
                    if agrees(&before, mask, 4) {
                        assert_ne!(
                            outcome,
                            Narrowing::Inconsistent,
                            "target={target}, region={code}"
                        );
                        assert!(agrees(&after, mask, 4));
                    }
                }
            }
        }
    }
}

#[test]
fn correlated_conditions_keep_all_models() {
    let mut nodes =
        FormulaNodes::new(FormulaParts::new((0..3).map(Node::atom).collect(), vec![]).unwrap());
    let mut append = nodes.transaction();
    let both = append
        .push(NodeView::And(&[0, 1]), usize::MAX, usize::MAX)
        .unwrap();
    let either = append
        .push(NodeView::Or(&[0, 1]), usize::MAX, usize::MAX)
        .unwrap();
    let guards = append
        .push_threshold_family(
            &[both, both, either, 2],
            &[2, 3, 10, 1],
            &[6, 16],
            usize::MAX,
            usize::MAX,
        )
        .unwrap();
    let falsum = append
        .push(NodeView::False, usize::MAX, usize::MAX)
        .unwrap();
    let upper = append
        .push(NodeView::Implies(guards[1], falsum), usize::MAX, usize::MAX)
        .unwrap();
    append.commit();
    let theory = Theory::new(
        3,
        nodes.into_parts(),
        vec![guards[0], upper],
        AdmissionLimits::default(),
    )
    .unwrap();
    let index = Narrower::new(&theory);
    let cancellation = Cancellation::default();
    let models: Vec<_> = (0..8)
        .filter(|&mask| {
            let candidate =
                Interpretation::new(&theory, (0..3).filter(|atom| mask & (1 << atom) != 0))
                    .unwrap();
            models(&theory, &candidate, Limits::default(), &cancellation).unwrap()
        })
        .collect();
    assert_ne!(models, [] as [usize; 0]);
    for code in 0..27 {
        let before = partial(code, 3);
        let mut after = before.clone();
        let outcome = close(
            &theory,
            &index,
            &mut after,
            &mut index.knowledge(),
            &mut NarrowingScratch::default(),
        )
        .0;
        for &mask in &models {
            if agrees(&before, mask, 3) {
                assert_ne!(outcome, Narrowing::Inconsistent);
                assert!(agrees(&after, mask, 3));
            }
        }
    }
}

#[test]
fn grouped_coefficients_retain_i128_width() {
    let terms: Vec<_> = (0..4)
        .flat_map(|condition| [(condition, u64::MAX), (condition, u64::MAX)])
        .collect();
    let coefficient = 2 * i128::from(u64::MAX);
    let target = coefficient + 1;
    let theory = interval(4, &terms, [target, target + 1]);
    let index = Narrower::new(&theory);
    assert_eq!(index.thresholds.rows[0].terms[0].1, coefficient);
    assert_eq!(
        close(
            &theory,
            &index,
            &mut PartialInterpretation::new(4),
            &mut index.knowledge(),
            &mut NarrowingScratch::default()
        )
        .0,
        Narrowing::Inconsistent
    );
}

#[test]
fn lattice_distance_handles_extreme_bounds() {
    assert!(!misses(0, i128::MAX, i128::MAX, i128::MAX).unwrap());
    assert!(misses(0, i128::MAX - 1, i128::MAX - 1, i128::MAX).unwrap());
    assert!(!misses(i128::MAX - 3, i128::MAX - 1, i128::MAX, 2).unwrap());
    assert!(!misses(7, 7, 7, 0).unwrap());
    assert!(misses(7, 8, 9, 0).unwrap());
}

#[test]
fn gcd_refinement_preserves_interval_intersections() {
    // One further coefficient can only enlarge the congruence lattice. The
    // large base also checks the overflow-safe distance representation.
    for divisor in 1..=16 {
        for weight in 1..=16 {
            let refined = gcd(divisor, weight, &mut Meter::local(u64::MAX))
                .map_err(zetesis_algebra::Failure::into_stop)
                .unwrap();
            for base in [0, 7, i128::MAX - 64] {
                for offset in 0..=16 {
                    for width in 0..=4 {
                        let lower = base + offset;
                        let upper = lower + width;
                        if !misses(base, lower, upper, divisor).unwrap() {
                            assert!(!misses(base, lower, upper, refined).unwrap());
                        }
                    }
                }
            }
        }
    }
}

fn closed_refutation_work(theory: &Theory, region: &mut PartialInterpretation) -> u64 {
    let index = Narrower::new(theory);
    assert_eq!(index.thresholds.rows.len(), 1);
    let mut knowledge = index.knowledge();
    assert_ne!(
        close(
            theory,
            &index,
            region,
            &mut knowledge,
            &mut NarrowingScratch::default(),
        )
        .0,
        Narrowing::Inconsistent
    );
    let Width::Compact16(known) = &mut knowledge.width else {
        panic!("the small residual fixture uses compact counters");
    };
    let mut work = Meter::local(u64::MAX);
    let result = NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
        hooks: crate::regions::reason_hooks::NoLog,
        known: known.borrow(),
        lists: &mut crate::regions::CommonScratch::default(),
        learning: &mut crate::regions::LearningScratch::default(),
    }
    .threshold_residual_check(&index, 0, &mut work)
    .map_err(zetesis_algebra::Failure::into_stop)
    .unwrap();
    assert!(result == Step::Unchanged);
    work.charged()
}

#[test]
fn unit_coefficient_ends_residual_scan() {
    let terms: Vec<_> = [(0, 1), (1, 1)]
        .into_iter()
        .chain((2..10).map(|atom| (atom, 6)))
        .chain((10..18).map(|atom| (atom, 10)))
        .collect();
    let theory = interval(18, &terms, [17, 18]);
    let mut region = PartialInterpretation::new(18);
    // Two unit coefficients leave no useful complement deduction. The retained
    // whole-row refutation primitive still needs only its row and first term.
    assert_eq!(closed_refutation_work(&theory, &mut region), 2);
    assert!((0..18).all(|atom| region.is_undefined(atom)));
}

#[test]
fn intersecting_residue_ends_scan_before_remaining_terms() {
    let theory = residual();
    let mut region = PartialInterpretation::new(65);
    assert!(region.assign(0, true));
    // The unit is fixed, so no remaining coefficient can give gcd 1. The first
    // 10 after the 6s gives gcd 2 and admits 17 = 1 + 16; the remaining 10s
    // cannot invalidate that lattice point. Each term read costs a tick, so a
    // receipt smaller than the row proves that the whole row was not scanned.
    assert!(closed_refutation_work(&theory, &mut region) < 65);
    assert!(region.is_true(0));
    assert!((1..65).all(|atom| region.is_undefined(atom)));
}

#[test]
fn euclidean_steps_preserve_work_refusal() {
    for maximum in 0..3 {
        let mut work = Meter::local(maximum);
        assert_eq!(
            gcd(8, 5, &mut work).map_err(zetesis_algebra::Failure::into_stop),
            Err(Stop::WorkLimit)
        );
        assert_eq!(work.charged(), maximum);
    }
    let mut work = Meter::local(4);
    assert_eq!(
        gcd(8, 5, &mut work).map_err(zetesis_algebra::Failure::into_stop),
        Ok(1)
    );
    assert_eq!(work.charged(), 4);
}

#[test]
fn unit_rows_do_not_allocate_residual_queue() {
    let theory = interval(8, &(0..8).map(|atom| (atom, 1)).collect::<Vec<_>>(), [3, 4]);
    let index = Narrower::new(&theory);
    assert!(!index.thresholds.has_residuals());
    assert!(!index.thresholds.has_relations());
    let mut scratch = NarrowingScratch::default();
    assert_ne!(
        close(
            &theory,
            &index,
            &mut PartialInterpretation::new(8),
            &mut index.knowledge(),
            &mut scratch
        )
        .0,
        Narrowing::Inconsistent
    );
    assert_eq!(scratch.common.threshold_rows.capacity(), 0);
    assert_eq!(scratch.common.pending_thresholds.capacity(), 0);
    assert_eq!(scratch.common.pending_residuals.capacity(), 0);
    assert_eq!(scratch.common.residual_rows.capacity(), 0);
    assert_eq!(scratch.common.residual_suffix.capacity(), 0);
    assert_eq!(scratch.common.possible_sums.capacity(), 0);
}

#[test]
fn arithmetic_notifications_preserve_transport_order() {
    let mut scratch = NarrowingScratch::default();
    scratch.common.prepare_thresholds(130).unwrap();
    scratch.common.prepare_residuals(130).unwrap();
    for row in [0, 63, 64, 129] {
        scratch.common.queue_residual(row);
        scratch.common.queue_residual(row);
    }
    scratch.common.queue_threshold(129);
    scratch.common.queue_threshold(63);
    scratch.common.queue_residual(63);
    // The earlier residual insertion must not move mandatory row 63 behind 129.
    assert_eq!(scratch.common.next_threshold(), Some(63));
    assert_eq!(scratch.common.next_threshold(), Some(129));
    assert_eq!(scratch.common.next_threshold(), None);
    for row in [129, 64, 63, 0] {
        assert_eq!(scratch.common.next_residual(), Some(row));
    }
    assert_eq!(scratch.common.next_residual(), None);
    assert!(
        scratch
            .common
            .pending_thresholds
            .iter()
            .all(|&word| word == 0)
    );
    assert!(
        scratch
            .common
            .pending_residuals
            .iter()
            .all(|&word| word == 0)
    );
    let retained = scratch.retained_bytes();
    scratch.common.queue_threshold(64);
    scratch.common.queue_residual(64);
    scratch.common.prepare(0);
    assert_eq!(scratch.common.next_threshold(), None);
    assert_eq!(scratch.common.next_residual(), None);
    scratch.common.queue_residual(64);
    assert_eq!(scratch.common.next_residual(), Some(64));
    assert_eq!(scratch.retained_bytes(), retained);
}

#[test]
fn row_queue_receipt_includes_both_worklists() {
    let mut scratch = NarrowingScratch::default();
    scratch.common.prepare_thresholds(130).unwrap();
    scratch.common.prepare_residuals(130).unwrap();
    assert!(scratch.common.pending_residuals.capacity() >= 3);
    assert!(scratch.common.residual_rows.capacity() >= 130);
    let entries = (scratch.common.threshold_rows.capacity()
        + scratch.common.residual_rows.capacity()) as u128
        * size_of::<usize>() as u128;
    let flags = (scratch.common.pending_thresholds.capacity()
        + scratch.common.pending_residuals.capacity()) as u128
        * size_of::<u64>() as u128;
    assert_eq!(scratch.retained_bytes(), entries + flags);
}

#[test]
fn stopped_residual_closures_do_not_poison_reuse() {
    let theory = grouped();
    let index = Narrower::new(&theory);
    let mut scratch = NarrowingScratch::default();
    let completed = close(
        &theory,
        &index,
        &mut PartialInterpretation::new(8),
        &mut index.knowledge(),
        &mut scratch,
    );
    for failure in [Stop::WorkLimit, Stop::Cancelled, Stop::Deadline] {
        for limit in 0..completed.1.work {
            let attempt = crate::test_support::stop_narrowing(&index.narrow_known_reserved(
                OriginalSubject::new(&theory, None),
                &mut PartialInterpretation::new(8),
                &mut index.knowledge(),
                &mut scratch,
                &Cancellation::default(),
                &mut zetesis_algebra::Meter::reserved(&mut Allowance {
                    remaining: limit,
                    failure,
                }),
            ));
            assert_eq!(attempt.result, Err(failure));
            assert_eq!(attempt.statistics.work, limit);
            let actual = close(
                &theory,
                &index,
                &mut PartialInterpretation::new(8),
                &mut index.knowledge(),
                &mut scratch,
            );
            assert_eq!(actual.0, completed.0);
            assert_eq!(actual.1.work, completed.1.work);
            assert_eq!(scratch.common.threshold_rows, [] as [usize; 0]);
            assert_eq!(scratch.common.residual_rows, [] as [usize; 0]);
            assert!(
                scratch
                    .common
                    .pending_thresholds
                    .iter()
                    .all(|&word| word == 0)
            );
            assert!(
                scratch
                    .common
                    .pending_residuals
                    .iter()
                    .all(|&word| word == 0)
            );
        }
    }
}

#[test]
fn pre_cancelled_residual_check_mutates_nothing() {
    let theory = grouped();
    let index = Narrower::new(&theory);
    let cancellation = Cancellation::default();
    cancellation.cancel();
    let mut scratch = NarrowingScratch::default();
    let mut region = PartialInterpretation::new(8);
    let original = region.clone();
    assert_eq!(
        crate::test_support::stop_narrowing(&index.narrow_known_reserved(
            OriginalSubject::new(&theory, None),
            &mut region,
            &mut index.knowledge(),
            &mut scratch,
            &cancellation,
            &mut zetesis_algebra::Meter::reserved(&mut Allowance {
                remaining: u64::MAX,
                failure: Stop::WorkLimit
            }),
        ))
        .result,
        Err(Stop::Cancelled)
    );
    assert_eq!(region, original);
    assert_eq!(scratch.retained_bytes(), 0);
}

#[test]
fn frozen_subjects_do_not_run_residual_checks() {
    let theory = interval(4, &[(0, 6), (1, 10), (2, 15), (3, 15)], [16, 18]);
    let index = Narrower::new(&theory);
    let cancellation = Cancellation::default();
    let mut workspace = EvaluationWorkspace::default();
    for mask in 0..16 {
        let original =
            Interpretation::new(&theory, (0..4).filter(|atom| mask & (1 << atom) != 0)).unwrap();
        let evaluation = workspace
            .evaluate(&original, EvaluationLimits::default(), &cancellation)
            .result
            .unwrap();
        let truth: Vec<_> = (0..theory.nodes().len())
            .map(|node| evaluation.node_truth(node).unwrap())
            .collect();
        for code in 0..81 {
            let mut scratch = NarrowingScratch::default();
            index
                .narrow_frozen_known(
                    FrozenSubject::new(&theory, &truth),
                    &mut partial(code, 4),
                    &mut index.frozen_knowledge(),
                    &mut scratch,
                    RegionLimits::default(),
                    &cancellation,
                )
                .result
                .unwrap();
            assert_eq!(scratch.common.threshold_rows.capacity(), 0);
            assert_eq!(scratch.common.pending_thresholds.capacity(), 0);
            assert_eq!(scratch.common.pending_residuals.capacity(), 0);
            assert_eq!(scratch.common.residual_rows.capacity(), 0);
            assert_eq!(scratch.common.residual_suffix.capacity(), 0);
            assert_eq!(scratch.common.possible_sums.capacity(), 0);
        }
    }
}

mod eligibility;
mod phase;

mod forcing;

mod reuse;
