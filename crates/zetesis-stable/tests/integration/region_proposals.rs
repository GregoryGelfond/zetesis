//! Parallel region production preserves candidates independently of membership.

use crate::support::batching::residual;
use crate::support::choice_theories;
use crate::support::formula_theories as theories;
use zetesis_theory_support::theories::theory;

use std::collections::BTreeSet;
use std::ops::RangeInclusive;

use crate::support::interpretations::stable_models as expected;
use zetesis_ferraris::{Node, Theory};
use zetesis_stable::{
    BatchError, BatchLimits, BatchVerdict, Cancellation, CompletionExecutor, Engagement,
    Incomplete, Limits, QueryDivision, RegionWalkEngagement, SearchLimits, StableModels,
};
use zetesis_test_support::counts::nonzero;

fn batch(count: usize) -> BatchLimits {
    BatchLimits {
        max_candidates: nonzero(count),
        max_pending_bytes: 1024 * 1024,
    }
}

fn proposed(theory: &Theory, limits: Limits) -> StableModels {
    StableModels::with_region_producers(theory, nonzero(4), limits, Cancellation::default())
        .unwrap()
}

fn cyclic_choices() -> Theory {
    let choices = choice_theories::choices(3);
    let mut nodes = choices.nodes().to_vec();
    let mut roots = choices.roots().to_vec();
    let left = nodes.len();
    nodes.extend([
        Node::atom(3),
        Node::atom(4),
        Node::implies(left, left + 1),
        Node::implies(left + 1, left),
    ]);
    roots.extend([left + 2, left + 3]);
    theory(5, nodes, roots)
}

fn general_cyclic_choices() -> Theory {
    let cycle = cyclic_choices();
    assert!(matches!(
        zetesis_ferraris::TightPlan::compile(
            &cycle,
            zetesis_ferraris::TightPlanLimits::default(),
            &Cancellation::default()
        ),
        Err(zetesis_ferraris::TightError::PositiveCycle { .. })
    ));
    // Combine exactly the two cycle roots. This equivalent general formula
    // preserves nonminimal proposals for the membership/index-sharing test.
    let mut nodes = cycle.nodes().to_vec();
    let mut roots = cycle.roots().to_vec();
    let cycle_roots = roots.split_off(roots.len() - 2);
    let combined = nodes.len();
    nodes.push(Node::and_pair([cycle_roots[0], cycle_roots[1]]));
    roots.push(combined);
    let theory = theory(cycle.atom_count(), nodes, roots);
    assert!(matches!(
        zetesis_ferraris::TightPlan::compile(
            &theory,
            zetesis_ferraris::TightPlanLimits::default(),
            &Cancellation::default()
        ),
        Err(zetesis_ferraris::TightError::UnsupportedRoot { root }) if root == combined
    ));
    let expected = expected(&theory);
    assert_eq!(
        expected,
        crate::support::interpretations::stable_models(&cycle)
    );
    theory
}

fn cyclic_query_region_bounds(answers: usize, countermodels: u64) -> RangeInclusive<usize> {
    // Stable queries each visit one region. Each unsupported cycle visits its
    // root and a countermodel; a parallel sibling may also be narrowed before
    // that countermodel absorbs the query.
    let countermodels = usize::try_from(countermodels).unwrap();
    let minimum = answers + 2 * countermodels;
    minimum..=minimum + countermodels
}

#[test]
fn shared_indexes_preserve_non_tight_answer_families() {
    let theory = general_cyclic_choices();
    let expected = expected(&theory);
    assert_eq!(expected.len(), 8);
    let mut scalar =
        StableModels::new(&theory, Limits::default(), Cancellation::default()).unwrap();
    let actual: BTreeSet<Vec<_>> = scalar
        .by_ref()
        .map(|answer| answer.unwrap().atoms().collect())
        .collect();
    assert_eq!(actual, expected);
    assert!(scalar.exhausted());
    let reference = scalar.statistics();
    assert!(reference.countermodel_queries > 0);
    assert!(
        reference.countermodels > 0,
        "present unsupported cycles must be rejected"
    );
    for (workers, engagement, division) in [2, 4].into_iter().flat_map(|workers| {
        [
            (workers, Engagement::Immediate, QueryDivision::WhenIdle),
            (workers, Engagement::Immediate, QueryDivision::Never),
            (workers, Engagement::Never, QueryDivision::WhenIdle),
        ]
    }) {
        let mut native = StableModels::with_region_workers_engaging(
            &theory,
            nonzero(workers),
            engagement,
            Limits::default(),
            Cancellation::default(),
        )
        .unwrap();
        native.set_query_division(division);
        let answers: Vec<Vec<_>> = native
            .by_ref()
            .map(|answer| answer.unwrap().atoms().collect())
            .collect();
        assert!(native.exhausted());
        assert_eq!(answers.len(), expected.len());
        assert_eq!(answers.into_iter().collect::<BTreeSet<_>>(), expected);
        let actual = native.statistics();
        let workers_record = actual.regions.unwrap().workers.unwrap();
        assert_eq!(workers_record.query_division.division, division);
        assert_engaged_as_selected(engagement, workers_record.engagement, workers);
        assert_eq!(actual.countermodel_queries, reference.countermodel_queries);
        assert_eq!(actual.countermodels, reference.countermodels);
        if engagement == Engagement::Immediate && division == QueryDivision::WhenIdle {
            let bounds = cyclic_query_region_bounds(expected.len(), reference.countermodels);
            assert!(
                bounds.contains(&actual.reduct.regions.regions),
                "{workers} workers: {:?}",
                actual.reduct.regions
            );
        } else {
            // Undivided queries retain exact receipts, even when candidate
            // enumeration runs on several workers. Each query starts fresh
            // and shares the original index.
            assert_eq!(actual.reduct.regions, reference.reduct.regions);
        }
        for count in [1, 64] {
            for completion_workers in [1, 4] {
                let mut search = StableModels::with_region_producers(
                    &theory,
                    nonzero(workers),
                    Limits::default(),
                    Cancellation::default(),
                )
                .unwrap();
                let mut completion = CompletionExecutor::new(nonzero(completion_workers)).unwrap();
                let mut found = BTreeSet::new();
                while !search.exhausted() {
                    for answer in search
                        .next_batch_with_completion(batch(count), &mut completion, residual)
                        .unwrap()
                    {
                        assert!(found.insert(answer.atoms().collect::<Vec<_>>()));
                    }
                }
                assert_eq!(found, expected);
                let actual = search.statistics();
                assert_eq!(actual.countermodel_queries, reference.countermodel_queries);
                assert_eq!(actual.countermodels, reference.countermodels);
                assert_eq!(actual.reduct.regions, reference.reduct.regions);
                assert_eq!(search.batch_statistics().residuals, actual.candidates);
            }
        }
    }
}

/// A walk engaged as its fixture selected: every worker launched when
/// immediate, none when never.
fn assert_engaged_as_selected(
    engagement: Engagement,
    record: RegionWalkEngagement,
    workers: usize,
) {
    match engagement {
        Engagement::Immediate => assert!(
            matches!(record, RegionWalkEngagement::Engaged { launched, .. } if launched == workers),
            "{record:?}"
        ),
        Engagement::Never => assert!(
            matches!(record, RegionWalkEngagement::Unengaged { .. }),
            "{record:?}"
        ),
        _ => unreachable!("the fixture selects immediate or never engagement"),
    }
}

#[test]
fn frontier_peaks_survive_complete_enumeration() {
    let theory = choice_theories::choices(5);
    for workers in [2, 4] {
        let mut search = StableModels::with_region_producers(
            &theory,
            nonzero(workers),
            Limits::default(),
            Cancellation::default(),
        )
        .unwrap();
        let mut prior = search.statistics().regions.unwrap().frontier.unwrap();
        assert_eq!(prior.regions, 1);
        assert!(prior.retained_bytes > 0);
        let mut actual = BTreeSet::new();
        while !search.exhausted() {
            for model in search.next_batch(batch(3), residual).unwrap() {
                assert!(actual.insert(model.atoms().collect::<Vec<_>>()));
            }
            let observed = search.statistics().regions.unwrap().frontier.unwrap();
            assert!(observed.regions <= observed.capacity);
            assert!(observed.peak_regions >= observed.regions);
            assert!(observed.peak_capacity >= observed.capacity);
            assert!(observed.peak_retained_bytes >= observed.retained_bytes);
            assert!(observed.peak_regions >= prior.peak_regions);
            assert!(observed.peak_capacity >= prior.peak_capacity);
            assert!(observed.peak_retained_bytes >= prior.peak_retained_bytes);
            prior = observed;
        }
        assert_eq!(actual, expected(&theory));
        assert_eq!(prior.regions, 0);
        assert!(prior.capacity > 0);
        assert!(prior.retained_bytes > 0);
        assert!(prior.peak_retained_bytes > prior.retained_bytes);
    }
}

#[test]
fn single_candidate_slates_keep_frontier_receipt_identities() {
    // With several producers a single-candidate slate's frontier is spread
    // over their deques by the schedule, so its receipts are not fixed; the
    // exact payload accounting is the frontier's own unit test. Every receipt
    // still holds no more regions than entry capacity, its peaks never fall,
    // and exhaustion leaves no queued region.
    let mut search = StableModels::with_region_producers(
        &choice_theories::three_choices_falsum_first(),
        nonzero(2),
        Limits::default(),
        Cancellation::default(),
    )
    .unwrap();
    let mut prior = search.statistics().regions.unwrap().frontier.unwrap();
    while !search.exhausted() {
        search.next_batch(batch(1), residual).unwrap();
        let observed = search.statistics().regions.unwrap().frontier.unwrap();
        assert!(observed.regions <= observed.capacity);
        assert!(observed.peak_regions >= prior.peak_regions.max(observed.regions));
        assert!(observed.peak_capacity >= prior.peak_capacity.max(observed.capacity));
        assert!(
            observed.peak_retained_bytes >= prior.peak_retained_bytes.max(observed.retained_bytes)
        );
        prior = observed;
    }
    assert_eq!(prior.regions, 0);
}

#[test]
fn stopped_frontier_retains_its_ownership_receipt() {
    let theory = choice_theories::choices(5);
    // Construction charges the producer extraction; the walk's start charges
    // the original index. The stop must fall inside production, after the
    // root's first narrowing, so the smallest such ceiling is found here.
    let walk = proposed(&theory, Limits::default())
        .statistics()
        .search
        .work
        + u64::try_from(theory.nodes().len() + theory.parts().occurrences()).unwrap();
    for extra in 1..4096 {
        let ceiling = walk + extra;
        let mut search = proposed(
            &theory,
            Limits {
                search: SearchLimits {
                    max_work: ceiling,
                    ..SearchLimits::default()
                },
                ..Limits::default()
            },
        );
        let before = search.statistics().regions.unwrap().frontier.unwrap();
        assert!(matches!(
            search.next_batch(batch(3), residual),
            Err(BatchError::Search(Incomplete::WorkLimit))
        ));
        let statistics = search.statistics();
        let regions = statistics.regions.unwrap();
        if regions.counts.regions < 2 {
            continue;
        }
        let after = regions.frontier.unwrap();
        // Every region taken was refuted, emitted, split into two queued
        // children, or stopped and queued again. So the frontier holds the
        // root, plus one per split, less the refuted and emitted ones: a
        // stopped region that was not queued again would be missing.
        let splits = usize::try_from(statistics.search.decisions).unwrap();
        assert_eq!(
            after.regions,
            1 + splits - regions.counts.refuted - regions.counts.leaves
        );
        assert!(after.retained_bytes > 0);
        assert!(after.peak_retained_bytes >= before.peak_retained_bytes);
        assert!(statistics.search.work <= ceiling);
        assert_eq!(statistics.stable_models, 0);
        assert!(!search.exhausted());
        return;
    }
    panic!("no ceiling stopped production after the root's narrowing");
}

#[test]
fn an_unmeasured_frontier_is_absent() {
    let theory = choice_theories::choices(1);
    let searches = [
        StableModels::new(&theory, Limits::default(), Cancellation::default()).unwrap(),
        StableModels::with_region_producers(
            &theory,
            nonzero(1),
            Limits::default(),
            Cancellation::default(),
        )
        .unwrap(),
    ];
    for search in searches {
        assert_eq!(search.statistics().regions.unwrap().frontier, None);
    }
}

#[test]
fn batched_producers_preserve_the_complete_answer_family() {
    let inputs = [
        theories::mixed(),
        choice_theories::choices(5),
        theory(
            2,
            vec![Node::atom(0), Node::atom(1), Node::or_pair([0, 1])],
            vec![2],
        ),
        theory(1, vec![Node::atom(0), Node::implies(0, 0)], vec![1]),
        theory(0, vec![], vec![]),
        theory(0, vec![Node::falsum()], vec![0]),
    ];
    for theory in inputs {
        let expected = expected(&theory);
        for count in [1, 3, 32] {
            let mut search = proposed(&theory, Limits::default());
            let mut actual = BTreeSet::new();
            while !search.exhausted() {
                for answer in search.next_batch(batch(count), residual).unwrap() {
                    assert!(actual.insert(answer.atoms().collect()));
                }
            }
            assert_eq!(actual, expected);
            assert_eq!(
                search.statistics().candidates,
                search.batch_statistics().committed
            );
            assert_eq!(search.batch_statistics().pending, 0);
        }
    }
}

#[test]
fn producers_leave_nonminimal_models_to_the_checker() {
    let theory = theory(
        2,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::implies(0, 1),
            Node::implies(1, 0),
            // The asserted conjunction preserves both roots while selecting
            // general membership, beyond optional positive certificates.
            Node::and_pair([2, 3]),
        ],
        vec![4],
    );
    let mut search = proposed(&theory, Limits::default());
    let mut received = BTreeSet::new();
    let result = search.next_batch(batch(8), |_, candidates| {
        received.extend(
            candidates
                .iter()
                .map(|candidate| candidate.atoms().collect::<Vec<_>>()),
        );
        Err::<Vec<BatchVerdict>, _>("inspection")
    });
    assert!(matches!(result, Err(BatchError::Checker("inspection"))));
    assert_eq!(received, BTreeSet::from([vec![], vec![0, 1]]));
    assert_eq!(search.statistics().countermodel_queries, 0);
    assert_eq!(search.statistics().stable_models, 0);
    assert_eq!(search.batch_statistics().pending, 2);
}

#[test]
fn a_checker_retry_retains_the_exact_proposals() {
    let theory = choice_theories::choices(6);
    let mut search = proposed(&theory, Limits::default());
    let mut first = Vec::new();
    let error = search.next_batch(batch(3), |_, candidates| {
        first = candidates
            .iter()
            .map(|candidate| candidate.atoms().collect::<Vec<_>>())
            .collect();
        Err::<Vec<BatchVerdict>, _>("device failure")
    });
    assert!(matches!(error, Err(BatchError::Checker("device failure"))));
    let before = search.statistics();
    let answers = search
        .next_batch(batch(3), |theory, candidates| {
            let retry: Vec<Vec<usize>> = candidates
                .iter()
                .map(|candidate| candidate.atoms().collect())
                .collect();
            assert_eq!(retry, first);
            residual(theory, candidates)
        })
        .unwrap();
    assert_eq!(answers.len(), 3);
    assert_eq!(search.statistics().candidates, before.candidates);
    assert_eq!(search.statistics().regions, before.regions);
}

#[test]
fn candidate_exhaustion_follows_the_completed_prefix() {
    let theory = choice_theories::choices(5);
    let limits = Limits {
        max_candidates: 2,
        ..Limits::default()
    };
    let mut search = proposed(&theory, limits);
    let answers = search.next_batch(batch(32), residual).unwrap();
    assert_eq!(answers.len(), 2);
    let result = search.next_batch(batch(32), residual);
    assert!(matches!(
        result,
        Err(BatchError::Search(Incomplete::CandidateLimit))
    ));
    assert!(!search.exhausted());
    assert_eq!(search.statistics().stable_models, 2);
    assert_eq!(search.batch_statistics().committed, 2);
}

#[test]
fn an_empty_family_needs_no_candidate_allowance() {
    let theory = theory(0, vec![Node::falsum()], vec![0]);
    let mut search = proposed(
        &theory,
        Limits {
            max_candidates: 0,
            ..Limits::default()
        },
    );
    assert!(search.next_batch(batch(3), residual).unwrap().is_empty());
    assert!(search.exhausted());
}

#[test]
fn production_respects_the_shared_work_ceiling() {
    let theory = choice_theories::choices(6);
    // The work charged when the walk starts: the producer extraction at
    // construction, then the original index, one unit per node and operand occurrence.
    let setup = proposed(&theory, Limits::default())
        .statistics()
        .search
        .work
        + u64::try_from(theory.nodes().len() + theory.parts().occurrences()).unwrap();
    for extra in [0, 1, 8, 64] {
        let ceiling = setup + extra;
        let limits = Limits {
            search: SearchLimits {
                max_work: ceiling,
                ..SearchLimits::default()
            },
            ..Limits::default()
        };
        let mut search = proposed(&theory, limits);
        let result = search.next_batch(batch(3), residual);
        assert!(matches!(
            result,
            Err(BatchError::Search(Incomplete::WorkLimit))
        ));
        let statistics = search.statistics();
        assert!(statistics.search.work <= ceiling);
        // Production was entered: the root's narrowing met the ceiling.
        assert!(statistics.regions.unwrap().counts.regions >= 1);
        assert!(!search.exhausted());
    }
}

#[test]
fn unvalidated_leaves_never_enter_a_checker_batch() {
    let theory = choice_theories::choices(5);
    let mut search = proposed(
        &theory,
        Limits {
            max_verification_work: 0,
            ..Limits::default()
        },
    );
    let mut calls = 0;
    let result = search.next_batch(batch(3), |theory, candidates| {
        calls += 1;
        residual(theory, candidates)
    });
    assert!(matches!(result, Err(BatchError::Search(_))));
    assert_eq!(calls, 0);
    assert_eq!(search.batch_statistics().pending, 0);
    assert_eq!(search.statistics().candidates, 0);
    assert!(!search.exhausted());
}

#[test]
fn a_restriction_reaches_the_retained_frontier() {
    let theory = choice_theories::choices(6);
    let mut search = proposed(&theory, Limits::default());
    let first = search.next_batch(batch(3), residual).unwrap();
    let restriction = choice_theories::theory_over(&theory, vec![Node::atom(5)], vec![0]);
    search.restrict_candidates(&restriction).unwrap();
    let mut seen: BTreeSet<Vec<usize>> = first
        .iter()
        .map(|answer| answer.atoms().collect())
        .collect();
    while !search.exhausted() {
        for answer in search.next_batch(batch(3), residual).unwrap() {
            assert!(answer.contains(5));
            assert!(seen.insert(answer.atoms().collect()));
        }
    }
    let expected: BTreeSet<Vec<usize>> = expected(&theory)
        .into_iter()
        .filter(|answer| answer.contains(&5))
        .chain(first.iter().map(|answer| answer.atoms().collect()))
        .collect();
    assert_eq!(seen, expected);
}

#[test]
fn scalar_consumption_retains_reduct_membership() {
    let theory = theories::mixed();
    let mut search = proposed(&theory, Limits::default());
    let found: BTreeSet<Vec<usize>> = search
        .by_ref()
        .map(|answer| answer.unwrap().atoms().collect())
        .collect();
    assert!(search.exhausted());
    assert_eq!(found, expected(&theory));
}
