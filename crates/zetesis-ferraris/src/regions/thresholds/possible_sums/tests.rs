//! Independent subset enumeration checks the relaxation, not its shift kernel.

use super::*;
use crate::regions::Width;
use crate::test_support::{SinglePermits, close, constructed_theory, push, world};
use crate::{Limits, Narrowing, NarrowingScratch, NodeView, PartialInterpretation, models};
use zetesis_algebra::Cancellation;

fn interval(atoms: usize, terms: &[(usize, u64)], bounds: [i128; 2]) -> crate::Theory {
    constructed_theory(atoms, |nodes| {
        let (conditions, weights): (Vec<_>, Vec<_>) = terms.iter().copied().unzip();
        let guards = nodes
            .push_threshold_family(&conditions, &weights, &bounds, usize::MAX, usize::MAX)
            .unwrap();
        let falsum = push(nodes, NodeView::False);
        let upper = push(nodes, NodeView::Implies(guards[1], falsum));
        vec![guards[0], upper]
    })
}

fn row(weights: &[i128]) -> Row {
    let mut terms: Vec<_> = weights
        .iter()
        .copied()
        .enumerate()
        .filter(|&(_, weight)| weight > 0)
        .collect();
    terms.sort_unstable_by_key(|&(condition, weight)| (std::cmp::Reverse(weight), condition));
    Row {
        terms,
        guards: vec![],
        total: weights.iter().sum(),
    }
}

fn state(row: &Row, sure: u64, never: u64, bounds: [i128; 2]) -> State {
    State {
        known: row
            .terms
            .iter()
            .filter(|&&(condition, _)| sure & (1 << condition) != 0)
            .map(|&(_, weight)| weight)
            .sum(),
        possible: row
            .terms
            .iter()
            .filter(|&&(condition, _)| never & (1 << condition) == 0)
            .map(|&(_, weight)| weight)
            .sum(),
        lower: bounds[0],
        upper: Some(bounds[1]),
        sure_guard: 0,
        never_guard: 0,
        true_term: 0,
        false_term: 0,
    }
}

#[test]
fn an_unattainable_value_with_unit_gcd_refutes() {
    let terms = [(0, 4), (1, 6), (2, 7), (3, 9)];
    let theory = interval(4, &terms, [12, 13]);
    let index = Narrower::new(&theory);
    let mut scratch = NarrowingScratch::default();
    assert_eq!(
        close(
            &theory,
            &index,
            &mut PartialInterpretation::new(4),
            &mut index.knowledge(),
            &mut scratch,
        )
        .0,
        Narrowing::Inconsistent
    );
    assert!(
        scratch.common.possible_sums.capacity() > 0,
        "the packed route ran"
    );
    assert!((0..16).all(|mask| {
        terms
            .iter()
            .filter(|&&(atom, _)| mask & (1 << atom) != 0)
            .map(|&(_, weight)| weight)
            .sum::<u64>()
            != 12
    }));
}

#[test]
fn every_small_completed_mask_matches_independent_subsets() {
    for a in 0..=4 {
        for b in 0..=4 {
            for c in 0..=4 {
                let data = row(&[a, b, c]);
                let mut words = Words::new(Vec::new());
                for code in 0..27 {
                    let mut remaining = code;
                    let (mut sure, mut never) = (0, 0);
                    for atom in 0..3 {
                        match remaining % 3 {
                            1 => sure |= 1 << atom,
                            2 => never |= 1 << atom,
                            _ => {}
                        }
                        remaining /= 3;
                    }
                    for lower in 0..=data.total + 1 {
                        for width in 1..=3 {
                            let bounds = [lower, lower + width];
                            let snapshot = state(&data, sure, never, bounds);
                            let Some(plan) = Plan::for_row(&data, snapshot) else {
                                continue;
                            };
                            let possible = (0..8).any(|mask| {
                                mask & sure == sure && mask & never == 0 && {
                                    let sum: i128 = [a, b, c]
                                        .iter()
                                        .enumerate()
                                        .filter(|&(atom, _)| mask & (1 << atom) != 0)
                                        .map(|(_, weight)| *weight)
                                        .sum();
                                    bounds[0] <= sum && sum < bounds[1]
                                }
                            });
                            // The mathematical operation is checked independently
                            // of the deliberately smaller production allowance.
                            let mut work = Meter::local(u64::MAX);
                            let actual = attempt(
                                &data,
                                &[sure],
                                &[never],
                                &mut words,
                                plan,
                                &mut Allowance {
                                    hooks: &mut crate::regions::reason_hooks::NoLog,
                                    remaining: u64::MAX,
                                    work: &mut work,
                                },
                            )
                            .unwrap();
                            assert_eq!(
                                actual == Step::Contradiction,
                                !possible,
                                "weights={:?}, code={code}, bounds={bounds:?}",
                                [a, b, c]
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn boundary_offsets_and_nonzero_bases_keep_exact_answers() {
    for weights in [[63, 64, 65, 129], [1, 64, 65, 129], [7, 9, 127, 129]] {
        let data = row(&weights);
        for (sure, never) in [(0, 0), (1, 0), (0, 1), (1, 2)] {
            for target in [63, 64, 65, 127, 128, 129, 130, 191, 192, 193] {
                let snapshot = state(&data, sure, never, [target, target + 1]);
                let Some(plan) = Plan::for_row(&data, snapshot) else {
                    continue;
                };
                let possible = (0..16).any(|mask| {
                    mask & sure == sure
                        && mask & never == 0
                        && weights
                            .iter()
                            .enumerate()
                            .filter(|&(atom, _)| mask & (1 << atom) != 0)
                            .map(|(_, weight)| *weight)
                            .sum::<i128>()
                            == target
                });
                let result = attempt(
                    &data,
                    &[sure],
                    &[never],
                    &mut Words::new(Vec::new()),
                    plan,
                    &mut Allowance {
                        hooks: &mut crate::regions::reason_hooks::NoLog,
                        remaining: u64::MAX,
                        work: &mut Meter::local(u64::MAX),
                    },
                )
                .unwrap();
                assert_eq!(result == Step::Contradiction, !possible);
            }
        }
    }
}

#[test]
fn a_witness_stops_inside_the_current_shift() {
    let data = row(&[63, 64, 65, 66]);
    let plan = Plan::for_row(&data, state(&data, 0, 0, [129, 130])).unwrap();
    let mut words = Words::new(Vec::new());
    let mut work = Meter::local(u64::MAX);
    assert!(matches!(
        attempt(
            &data,
            &[0],
            &[0],
            &mut words,
            plan,
            &mut Allowance {
                hooks: &mut crate::regions::reason_hooks::NoLog,
                remaining: plan.visits as u64,
                work: &mut work,
            },
        ),
        Ok(Step::Unchanged)
    ));
    // Allocate, clear three words and seed; then three coefficients and three
    // source words. The 64+65 witness precedes the lower source word for +65.
    assert_eq!(work.charged(), 11);
    assert!(bit(&words, 129));
    assert!(
        !bit(&words, 128),
        "the lower-source sum 63+65 is not formed"
    );
    assert!(!bit(&words, 65), "the lower source word was not shifted");
}

#[test]
fn a_witness_publishes_no_knowledge() {
    let theory = interval(4, &[(0, 63), (1, 64), (2, 65), (3, 66)], [129, 130]);
    let index = Narrower::new(&theory);
    let mut knowledge = index.knowledge();
    let Width::Compact16(known) = &mut knowledge.width else {
        unreachable!()
    };
    let before = state(&index.thresholds.rows[0], 0, 0, [129, 130]);
    known.thresholds[0] = before;
    let masks = known.masks.slices().map(<[u64]>::to_vec);
    let mut scratch = NarrowingScratch::default();
    assert!(matches!(
        NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
            hooks: crate::regions::reason_hooks::NoLog,
            known: known.borrow(),
            lists: &mut scratch.common,
            learning: &mut scratch.learning,
        }
        .threshold_possible_sums(&index, 0, &mut Meter::local(u64::MAX))
        .map_err(zetesis_algebra::Failure::into_stop),
        Ok(Step::Unchanged)
    ));
    assert_eq!(known.thresholds[0], before);
    assert_eq!(known.masks.slices(), masks.each_ref().map(Vec::as_slice));
    assert!(
        scratch.common.possible_sums.capacity() > 0,
        "the packed route ran"
    );
    assert!(
        scratch.common.possible_sums.is_empty(),
        "partial output is discarded"
    );
    assert_eq!(scratch.common.nodes, [] as [(usize, bool); 0]);
    assert_eq!(scratch.common.threshold_rows, [] as [usize; 0]);
    assert_eq!(scratch.common.heads, [] as [usize; 0]);
}

#[test]
fn optional_refusal_before_a_witness_remains_incomplete() {
    let data = row(&[63, 64, 65, 66]);
    let plan = Plan::for_row(&data, state(&data, 0, 0, [129, 130])).unwrap();
    for limit in 0_u64..11 {
        let mut words = Words::new(Vec::new());
        let mut work = Meter::local(u64::MAX);
        assert!(matches!(
            attempt(
                &data,
                &[0],
                &[0],
                &mut words,
                plan,
                &mut Allowance {
                    hooks: &mut crate::regions::reason_hooks::NoLog,
                    remaining: limit,
                    work: &mut work,
                },
            ),
            Err(AttemptFailure::Declined)
        ));
        assert_eq!(work.charged(), limit);
        assert!(matches!(
            attempt(
                &data,
                &[0],
                &[0],
                &mut words,
                plan,
                &mut Allowance {
                    hooks: &mut crate::regions::reason_hooks::NoLog,
                    remaining: plan.visits as u64,
                    work: &mut Meter::local(u64::MAX),
                },
            ),
            Ok(Step::Unchanged)
        ));
    }
}

#[test]
fn global_refusal_before_a_witness_keeps_its_kind() {
    let data = row(&[63, 64, 65, 66]);
    let plan = Plan::for_row(&data, state(&data, 0, 0, [129, 130])).unwrap();
    for failure in [Stop::WorkLimit, Stop::Cancelled, Stop::Deadline] {
        for limit in 0_u64..11 {
            let mut quota = SinglePermits::new(limit, failure);
            let mut work = Meter::reserved(&mut quota);
            let mut words = Words::new(Vec::new());
            assert!(matches!(
                attempt(
                    &data,
                    &[0],
                    &[0],
                    &mut words,
                    plan,
                    &mut Allowance {
                    hooks: &mut crate::regions::reason_hooks::NoLog,
                        remaining: plan.visits as u64,
                        work: &mut work,
                    },
                ),
                Err(AttemptFailure::Stopped(actual)) if actual.into_stop() == failure
            ));
            assert_eq!(work.charged(), limit);
            assert!(matches!(
                attempt(
                    &data,
                    &[0],
                    &[0],
                    &mut words,
                    plan,
                    &mut Allowance {
                        hooks: &mut crate::regions::reason_hooks::NoLog,
                        remaining: plan.visits as u64,
                        work: &mut Meter::local(u64::MAX),
                    },
                ),
                Ok(Step::Unchanged)
            ));
        }
    }
}

#[test]
fn optional_declines_do_not_become_refutations() {
    let data = row(&[4, 6, 7, 9]);
    let plan = Plan::for_row(&data, state(&data, 0, 0, [12, 13])).unwrap();
    let mut complete_work = Meter::local(u64::MAX);
    assert!(matches!(
        attempt(
            &data,
            &[0],
            &[0],
            &mut Words::new(Vec::new()),
            plan,
            &mut Allowance {
                hooks: &mut crate::regions::reason_hooks::NoLog,
                remaining: plan.visits as u64,
                work: &mut complete_work,
            },
        ),
        Ok(Step::Contradiction)
    ));
    assert!(complete_work.charged() <= plan.visits as u64);
    for limit in 0..complete_work.charged() {
        let mut work = Meter::local(u64::MAX);
        let mut words = Words::new(Vec::new());
        assert!(matches!(
            attempt(
                &data,
                &[0],
                &[0],
                &mut words,
                plan,
                &mut Allowance {
                    hooks: &mut crate::regions::reason_hooks::NoLog,
                    remaining: limit,
                    work: &mut work,
                },
            ),
            Err(AttemptFailure::Declined)
        ));
        assert_eq!(work.charged(), limit);
        assert!(matches!(
            attempt(
                &data,
                &[0],
                &[0],
                &mut words,
                plan,
                &mut Allowance {
                    hooks: &mut crate::regions::reason_hooks::NoLog,
                    remaining: plan.visits as u64,
                    work: &mut Meter::local(u64::MAX),
                },
            ),
            Ok(Step::Contradiction)
        ));
    }
}

/// Visits one complete check charges, with a short or a fitting mask, in an
/// ordinary closure or a Used replay.
fn complete_check_visits(fits: bool, replay: bool) -> u64 {
    let data = row(&[4, 6, 7, 9]);
    let plan = Plan::for_row(&data, state(&data, 0, 0, [12, 13])).unwrap();
    let mut words = Words::new(Vec::with_capacity(if fits { plan.words } else { 0 }));
    let mut work = Meter::local(u64::MAX);
    let refuted = if replay {
        let (mut remaining, mut peak) = (u64::MAX, 0);
        let mut scope = crate::regions::reason_hooks::Scope {
            remaining: &mut remaining,
            byte_limit: 0,
            peak: &mut peak,
        };
        let mut allowance = Allowance {
            hooks: &mut scope,
            remaining: plan.visits as u64,
            work: &mut work,
        };
        matches!(
            attempt(&data, &[0], &[0], &mut words, plan, &mut allowance),
            Ok(Step::Contradiction)
        )
    } else {
        let mut allowance = Allowance {
            hooks: &mut crate::regions::reason_hooks::NoLog,
            remaining: plan.visits as u64,
            work: &mut work,
        };
        matches!(
            attempt(&data, &[0], &[0], &mut words, plan, &mut allowance),
            Ok(Step::Contradiction)
        )
    };
    assert!(refuted);
    work.charged()
}

#[test]
fn a_replay_pays_the_allocation_visit_even_when_its_mask_fits() {
    // So a replay never needs fewer visits than the ordinary check at the
    // same knowledge, and cannot complete a check its narrowing declined for
    // want of visits.
    let ordinary = complete_check_visits(false, false);
    assert_eq!(complete_check_visits(true, false), ordinary - 1);
    assert_eq!(complete_check_visits(true, true), ordinary);
}

/// Whether one attempt at a row state refutes under `allowance` visits: an
/// ordinary check with a short or a fitting mask, or a replay's with a mask
/// that fits. No plan, a witness and a decline all leave the row unrefuted.
fn refutes(
    data: &Row,
    decided: [u64; 2],
    bounds: [i128; 2],
    allowance: u64,
    replay: bool,
    fits: bool,
) -> bool {
    let [sure, never] = decided;
    let Some(plan) = Plan::for_row(data, state(data, sure, never, bounds)) else {
        return false;
    };
    let mut words = Words::new(Vec::with_capacity(if fits { plan.words } else { 0 }));
    let mut work = Meter::local(u64::MAX);
    let step = if replay {
        let (mut remaining, mut peak) = (u64::MAX, 0);
        let mut scope = crate::regions::reason_hooks::Scope {
            remaining: &mut remaining,
            byte_limit: 0,
            peak: &mut peak,
        };
        let mut budget = Allowance {
            hooks: &mut scope,
            remaining: allowance,
            work: &mut work,
        };
        attempt(data, &[sure], &[never], &mut words, plan, &mut budget).ok()
    } else {
        let mut budget = Allowance {
            hooks: &mut crate::regions::reason_hooks::NoLog,
            remaining: allowance,
            work: &mut work,
        };
        attempt(data, &[sure], &[never], &mut words, plan, &mut budget).ok()
    };
    step == Some(Step::Contradiction)
}

/// Every decided extension `[sure, never]` of `decided` over `terms`
/// conditions, `decided` itself included.
fn extensions(terms: usize, decided: [u64; 2]) -> Vec<[u64; 2]> {
    let open: Vec<usize> = (0..terms)
        .filter(|&term| (decided[0] | decided[1]) & (1 << term) == 0)
        .collect();
    let mut all = Vec::new();
    for code in 0..3_usize.pow(u32::try_from(open.len()).unwrap()) {
        let [mut sure, mut never] = decided;
        let mut rest = code;
        for &term in &open {
            match rest % 3 {
                1 => sure |= 1 << term,
                2 => never |= 1 << term,
                _ => {}
            }
            rest /= 3;
        }
        all.push([sure, never]);
    }
    all
}

/// The allowance a row is granted: one visit per `u64` word of its
/// `(condition, weight)` payload, as `Plan::for_row` computes it.
fn row_allowance(data: &Row) -> u64 {
    u64::try_from(data.terms.len() * size_of::<(usize, i128)>() / size_of::<u64>()).unwrap()
}

/// What a sweep reached, one count per kind of case.
#[derive(Default)]
struct Reach {
    /// Refutations a narrowing declined inside its scan, past its preparation.
    scan_declines: usize,
    /// Among those, the declines at the allowance production grants.
    granted_declines: usize,
    /// Plans whose mask spans more than one word.
    multiword_plans: usize,
    /// Residual intervals whose mask is too wide for the row's allowance.
    too_wide: usize,
}

/// Check the replay skip's premise for `weights` on every pair of decided
/// states, the more precise extending the less, on every pair of
/// `intervals` nested the same way, and at every allowance up to the row's.
fn sweep(weights: &[i128], intervals: &[[i128; 2]], reach: &mut Reach) {
    let data = row(weights);
    let terms = weights.len();
    for less in extensions(terms, [0, 0]) {
        for more in extensions(terms, less) {
            let known: i128 = (0..terms)
                .filter(|&t| more[0] & (1 << t) != 0)
                .map(|t| weights[t])
                .sum();
            let possible: i128 = (0..terms)
                .filter(|&t| more[1] & (1 << t) == 0)
                .map(|t| weights[t])
                .sum();
            for &wide in intervals {
                for &narrow in intervals
                    .iter()
                    .filter(|n| n[0] >= wide[0] && n[1] <= wide[1])
                {
                    // Ordinary bounds would already refute a narrowing
                    // whose sure sum reaches its upper bound or whose
                    // possible sum misses its lower one.
                    if known >= narrow[1] || possible < narrow[0] {
                        continue;
                    }
                    let current = state(&data, more[0], more[1], narrow);
                    let plan = Plan::for_row(&data, current);
                    match plan {
                        // The sweep's bound is the allowance the plan grants.
                        Some(plan) => {
                            assert_eq!(u64::try_from(plan.visits).unwrap(), row_allowance(&data));
                            if plan.words > 1 {
                                reach.multiword_plans += 1;
                            }
                        }
                        None if current.has_residual_interval() => reach.too_wide += 1,
                        None => {}
                    }
                    // A short mask's preparation takes its words and two more
                    // visits; a decline past that happens inside the scan.
                    let prepared =
                        plan.map_or(u64::MAX, |plan| u64::try_from(plan.words + 2).unwrap());
                    let ample = refutes(&data, more, narrow, u64::MAX, false, false);
                    for allowance in 0..=row_allowance(&data) {
                        for fits in [false, true] {
                            if refutes(&data, more, narrow, allowance, false, fits) {
                                continue;
                            }
                            if ample && allowance > prepared {
                                reach.scan_declines += 1;
                                if allowance == row_allowance(&data) {
                                    reach.granted_declines += 1;
                                }
                            }
                            assert!(
                                !refutes(&data, less, wide, allowance, true, true),
                                "{weights:?} replay {less:?} {wide:?} vs narrowing {more:?} {narrow:?} at {allowance}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_replay_refutes_no_row_its_more_precise_narrowing_left_unrefuted() {
    // The replay skip rests on this. At every allowance up to the one the row
    // is granted, a replay at less precise knowledge (fewer decided
    // conditions, a wider interval) refutes only where the narrowing at the
    // more precise knowledge does, whether the narrowing met a witness, had
    // no plan or declined for want of visits.
    let mut reach = Reach::default();
    for weights in [&[3_i128, 5, 8][..], &[2, 5, 9]] {
        // Small rows: every interval of a few widths, one-word masks.
        let total: i128 = weights.iter().sum();
        let mut intervals = Vec::new();
        for lower in 1..=total {
            for width in [1, 2, 4, total + 1 - lower] {
                if lower + width <= total + 1 {
                    intervals.push([lower, lower + width]);
                }
            }
        }
        intervals.dedup();
        sweep(weights, &intervals, &mut reach);
    }
    // A wide row: endpoints at and beside word boundaries give masks of
    // several words, and the widest intervals need more words than the row's
    // allowance admits.
    let endpoints = [1, 64, 65, 129, 200, 330, 449, 661];
    let intervals: Vec<[i128; 2]> = endpoints
        .iter()
        .enumerate()
        .flat_map(|(start, &lower)| {
            endpoints[start + 1..]
                .iter()
                .map(move |&upper| [lower, upper])
        })
        .collect();
    sweep(&[130, 200, 330], &intervals, &mut reach);
    // A row whose refutation needs more visits than its allowance grants: no
    // subset of 200, 201, 202 and 203 sums to 300.
    let endpoints = [1, 300, 301, 402, 807];
    let intervals: Vec<[i128; 2]> = endpoints
        .iter()
        .enumerate()
        .flat_map(|(start, &lower)| {
            endpoints[start + 1..]
                .iter()
                .map(move |&upper| [lower, upper])
        })
        .collect();
    sweep(&[200, 201, 202, 203], &intervals, &mut reach);
    assert!(
        reach.scan_declines > 0,
        "the sweep reaches declines inside the scan"
    );
    assert!(
        reach.granted_declines > 0,
        "the sweep reaches declines at the granted allowance"
    );
    assert!(
        reach.multiword_plans > 0,
        "the sweep reaches multi-word masks"
    );
    assert!(
        reach.too_wide > 0,
        "the sweep reaches masks too wide to plan"
    );
}

#[test]
fn global_refusals_keep_their_kind_and_retry_from_zero() {
    let data = row(&[4, 6, 7, 9]);
    let plan = Plan::for_row(&data, state(&data, 0, 0, [12, 13])).unwrap();
    let mut complete_work = Meter::local(u64::MAX);
    attempt(
        &data,
        &[0],
        &[0],
        &mut Words::new(Vec::new()),
        plan,
        &mut Allowance {
            hooks: &mut crate::regions::reason_hooks::NoLog,
            remaining: plan.visits as u64,
            work: &mut complete_work,
        },
    )
    .unwrap();
    for failure in [Stop::WorkLimit, Stop::Cancelled, Stop::Deadline] {
        for limit in 0..complete_work.charged() {
            let mut quota = SinglePermits::new(limit, failure);
            let mut work = Meter::reserved(&mut quota);
            let mut words = Words::new(Vec::new());
            assert!(matches!(
                attempt(
                    &data,
                    &[0],
                    &[0],
                    &mut words,
                    plan,
                    &mut Allowance {
                    hooks: &mut crate::regions::reason_hooks::NoLog,
                        remaining: plan.visits as u64,
                        work: &mut work,
                    },
                ),
                Err(AttemptFailure::Stopped(actual)) if actual.into_stop() == failure
            ));
            assert_eq!(work.charged(), limit);
            assert!(matches!(
                attempt(
                    &data,
                    &[0],
                    &[0],
                    &mut words,
                    plan,
                    &mut Allowance {
                        hooks: &mut crate::regions::reason_hooks::NoLog,
                        remaining: plan.visits as u64,
                        work: &mut Meter::local(u64::MAX),
                    },
                ),
                Ok(Step::Contradiction)
            ));
        }
    }
}

#[test]
fn representation_ineligibility_has_no_work_or_storage() {
    for (weights, bounds) in [
        (vec![1; 4], [2, 3]),
        (vec![4, 6, 7, 9], [0, 13]),
        (vec![4, 6, 7, 9], [12, 27]),
        (
            vec![1, i128::MAX / 4, i128::MAX / 3],
            [i128::MAX / 8, i128::MAX / 7],
        ),
    ] {
        let data = row(&weights);
        let state = state(&data, 0, 0, bounds);
        assert!(Plan::for_row(&data, state).is_none());
    }
    let theory = interval(4, &[(0, 1), (1, 1), (2, 1), (3, 1)], [2, 3]);
    let index = Narrower::new(&theory);
    let mut knowledge = index.knowledge();
    let Width::Compact16(known) = &mut knowledge.width else {
        unreachable!()
    };
    known.thresholds[0].lower = 2;
    known.thresholds[0].upper = Some(3);
    let mut scratch = NarrowingScratch::default();
    let mut work = Meter::local(0);
    assert!(matches!(
        NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
            hooks: crate::regions::reason_hooks::NoLog,
            known: known.borrow(),
            lists: &mut scratch.common,
            learning: &mut scratch.learning,
        }
        .threshold_possible_sums(&index, 0, &mut work)
        .map_err(zetesis_algebra::Failure::into_stop),
        Ok(Step::Unchanged)
    ));
    assert_eq!(work.charged(), 0);
    assert_eq!(scratch.common.possible_sums.capacity(), 0);
}

#[test]
fn allocation_refusal_keeps_typed_failure_and_allows_retry() {
    let impossible = Plan {
        lower: 1,
        maximum: usize::MAX,
        words: usize::MAX,
        visits: usize::MAX,
    };
    let mut words = Words::new(vec![u64::MAX]);
    assert!(matches!(
        prepare(
            &mut words,
            impossible,
            &mut Allowance {
                hooks: &mut crate::regions::reason_hooks::NoLog,
                remaining: u64::MAX,
                work: &mut Meter::local(u64::MAX),
            }
        ),
        Err(AttemptFailure::Stopped(Failure::Stopped(Stop::Allocation)))
    ));
    let data = row(&[4, 6, 7, 9]);
    let plan = Plan::for_row(&data, state(&data, 0, 0, [12, 13])).unwrap();
    assert!(matches!(
        attempt(
            &data,
            &[0],
            &[0],
            &mut words,
            plan,
            &mut Allowance {
                hooks: &mut crate::regions::reason_hooks::NoLog,
                remaining: plan.visits as u64,
                work: &mut Meter::local(u64::MAX),
            }
        ),
        Ok(Step::Contradiction)
    ));
}

#[test]
fn scratch_is_accounted_and_contains_no_sibling_authority() {
    let mut scratch = NarrowingScratch::default();
    for target in [12, 13, 12] {
        let theory = interval(4, &[(0, 4), (1, 6), (2, 7), (3, 9)], [target, target + 1]);
        let index = Narrower::new(&theory);
        let result = close(
            &theory,
            &index,
            &mut PartialInterpretation::new(4),
            &mut index.knowledge(),
            &mut scratch,
        );
        assert_eq!(result.0 == Narrowing::Inconsistent, target == 12);
        assert!(scratch.common.possible_sums.capacity() > 0);
        let before = scratch.retained_bytes();
        let capacity = scratch.common.possible_sums.capacity();
        scratch.common.prepare(4);
        assert!(scratch.common.possible_sums.is_empty());
        assert_eq!(scratch.retained_bytes(), before);
        scratch.common.possible_sums = Words::new(Vec::new());
        assert_eq!(
            scratch.retained_bytes() + capacity as u128 * size_of::<u64>() as u128,
            before
        );
    }
}

#[test]
fn repeated_and_correlated_conditions_preserve_every_model() {
    let theory = constructed_theory(3, |nodes| {
        let both = push(nodes, NodeView::And(&[0, 1]));
        let either = push(nodes, NodeView::Or(&[0, 1]));
        let guards = nodes
            .push_threshold_family(
                &[both, both, either, 2],
                &[2, 2, 6, 7],
                &[10, 14],
                usize::MAX,
                usize::MAX,
            )
            .unwrap();
        let falsum = push(nodes, NodeView::False);
        let upper = push(nodes, NodeView::Implies(guards[1], falsum));
        vec![guards[0], upper]
    });
    let index = Narrower::new(&theory);
    assert_eq!(index.thresholds.rows[0].terms.len(), 3);
    let expected: Vec<_> = (0..8)
        .filter(|&mask| {
            models(
                &theory,
                &world(&theory, mask),
                Limits::default(),
                &Cancellation::default(),
            )
            .unwrap()
        })
        .collect();
    assert_ne!(expected, [] as [usize; 0]);
    for code in 0..27 {
        let mut remainder = code;
        let mut region = PartialInterpretation::new(3);
        for atom in 0..3 {
            match remainder % 3 {
                1 => assert!(region.assign(atom, true)),
                2 => assert!(region.assign(atom, false)),
                _ => {}
            }
            remainder /= 3;
        }
        let compatible: Vec<_> = expected
            .iter()
            .copied()
            .filter(|&mask| {
                (0..3).all(|atom| {
                    region
                        .value(atom)
                        .is_none_or(|value| value == (mask & (1 << atom) != 0))
                })
            })
            .collect();
        let outcome = close(
            &theory,
            &index,
            &mut region,
            &mut index.knowledge(),
            &mut NarrowingScratch::default(),
        )
        .0;
        for mask in compatible {
            assert_ne!(outcome, Narrowing::Inconsistent);
            assert!((0..3).all(|atom| {
                region
                    .value(atom)
                    .is_none_or(|value| value == (mask & (1 << atom) != 0))
            }));
        }
    }
}

#[test]
fn an_independent_sum_does_not_establish_a_model() {
    let theory = constructed_theory(3, |nodes| {
        let falsum = push(nodes, NodeView::False);
        let negative = push(nodes, NodeView::Implies(0, falsum));
        let guards = nodes
            .push_threshold_family(
                &[0, negative, 1, 2],
                &[4, 6, 7, 9],
                &[10, 11],
                usize::MAX,
                usize::MAX,
            )
            .unwrap();
        let upper = push(nodes, NodeView::Implies(guards[1], falsum));
        vec![guards[0], upper]
    });
    let index = Narrower::new(&theory);
    let data = &index.thresholds.rows[0];
    // The independent sum 4+6 exists, but its two conditions are complements.
    // The relaxation may decline refutation; it cannot certify that sum as a
    // compatible Boolean assignment or as an answer set.
    let plan = Plan::for_row(data, state(data, 0, 0, [10, 11])).unwrap();
    assert!(matches!(
        attempt(
            data,
            &[0],
            &[0],
            &mut Words::new(Vec::new()),
            plan,
            &mut Allowance {
                hooks: &mut crate::regions::reason_hooks::NoLog,
                remaining: plan.visits as u64,
                work: &mut Meter::local(u64::MAX),
            }
        ),
        Ok(Step::Unchanged)
    ));
    assert!((0..8).all(|mask| {
        !models(
            &theory,
            &world(&theory, mask),
            Limits::default(),
            &Cancellation::default(),
        )
        .unwrap()
    }));
}

fn used_sum_gap_theory() -> crate::Theory {
    constructed_theory(6, |nodes| {
        let guards = nodes
            .push_threshold_family(
                &[2, 3, 4, 5],
                &[6, 7, 9, 10],
                &[11, 12],
                usize::MAX,
                usize::MAX,
            )
            .unwrap();
        let falsum = push(nodes, NodeView::False);
        let upper = push(nodes, NodeView::Implies(guards[1], falsum));
        vec![
            push(nodes, NodeView::Implies(0, guards[0])),
            push(nodes, NodeView::Implies(1, upper)),
        ]
    })
}

#[test]
fn logged_possible_sum_hook_retains_both_interval_reasons() {
    use crate::regions::counters::Initialized;
    use crate::regions::reason_hooks::{Facts, Logged, Probe, Scope};
    use crate::regions::reasons::{Event, PackedReasons};

    let theory = used_sum_gap_theory();
    let index = Narrower::new(&theory);
    assert_eq!(index.thresholds.rows.len(), 1);
    let data = &index.thresholds.rows[0];
    let closed = state(data, 0, 0, [11, 12]);
    // The ordinary interval checks and single-coefficient forcing cannot
    // refute or decide an open condition in this prepared closed snapshot.
    assert!(closed.lower <= closed.possible);
    assert!(closed.known.max(closed.lower) < closed.upper.unwrap());
    assert!(data.terms.iter().all(|&(_, weight)| {
        weight <= closed.possible - closed.lower && weight < closed.upper.unwrap() - closed.known
    }));
    let mut knowledge = index.knowledge();
    let Width::Compact16(known) = &mut knowledge.width else {
        panic!("the small fixture uses compact counters");
    };
    known.thresholds[0] = closed;
    let masks = known.masks.slices().map(<[u64]>::to_vec);
    let mut scratch = NarrowingScratch::default();
    // These are reused owner buffers, as in bounded Used replay. No target
    // fact or contradictory cone is seeded by the test.
    scratch
        .common
        .residual_suffix
        .reserve_exact(data.terms.len() + 1);
    scratch.common.possible_sums = Words::new(vec![0]);
    let facts = Facts::new(theory.nodes().len(), theory.atom_count(), 1).unwrap();
    let mut work = Meter::local(u64::MAX);
    let mut remaining = u64::MAX;
    let mut peak = 0;
    let bytes = 1 << 20;
    let mut log = {
        let mut event = Event::new(&mut work, &mut remaining, bytes, &mut peak);
        let mut log = PackedReasons::new(facts.len(), 2, &mut event).unwrap();
        log.assumption(facts.atom(0, true), 1, &mut event).unwrap();
        log.assumption(facts.atom(1, true), 3, &mut event).unwrap();
        // The ORIGINAL roots justify these two independent requirement cones.
        // They are input-dependent rules, not empty-cone axioms.
        log.rule(
            facts.requirement(0, false),
            &[facts.atom(0, true)],
            &mut event,
        )
        .unwrap();
        log.rule(
            facts.requirement(0, true),
            &[facts.atom(1, true)],
            &mut event,
        )
        .unwrap();
        log
    };
    {
        let mut closure = NarrowingState::<_, zetesis_algebra::AnswerSetsSought, _> {
            known: known.borrow(),
            lists: &mut scratch.common,
            learning: &mut scratch.learning,
            hooks: Logged {
                probe: Probe {
                    scope: Scope {
                        remaining: &mut remaining,
                        byte_limit: bytes,
                        peak: &mut peak,
                    },
                    // Threshold sums read no chain count.
                    initialized: &mut Initialized::default(),
                },
                log: &mut log,
                facts,
            },
        };
        assert!(matches!(
            closure.threshold_residual(&index, 0, &mut work).unwrap(),
            Step::Unchanged
        ));
        assert_eq!(closure.lists.nodes, [] as [(usize, bool); 0]);
        assert!(matches!(
            closure
                .threshold_possible_sums(&index, 0, &mut work)
                .unwrap(),
            Step::Contradiction
        ));
    }
    assert_eq!(known.masks.slices(), masks.each_ref().map(Vec::as_slice));
    assert_eq!(
        log.cone(
            facts.contradiction(),
            &mut Event::new(&mut work, &mut remaining, bytes, &mut peak)
        )
        .unwrap(),
        &[1, 3]
    );
    assert!(scratch.common.possible_sums.is_empty());
}
