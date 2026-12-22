//! Original degree breaks ties after joint propagation of candidate restrictions.

use super::super::{
    CandidateKnowledge, CandidateReading, Conditions, Narrower, PartialInterpretation,
    RegionCounts, narrow,
};
use super::{budget, theory};
use crate::ferraris::conditions::Bound;
use crate::{Cancellation, Incomplete};
use zetesis_algebra::partial_interpretation::Entry;
use zetesis_ferraris::{
    ChoiceHeads, LearningLimits, Narrowing, NarrowingScratch, Node, OriginalSubject, RegionLimits,
    SmallPolicy, Theory,
};

fn original() -> Theory {
    // `(b → c) → a`: its only unknown parent reads b and c, so b ranks first.
    theory(
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::implies(1, 2),
            Node::implies(3, 0),
        ],
        vec![4],
    )
}

fn prefer_a() -> Theory {
    // Two unknown implications read a; b and c each occur in just one.
    // This separates the primary degree from the original's secondary degree.
    theory(
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::implies(0, 1),
            Node::implies(0, 2),
            Node::implies(3, 2),
            Node::implies(4, 1),
        ],
        vec![5, 6],
    )
}

fn prefer_c() -> Theory {
    // `(c → a) → b` and `(c → b) → a` leave c with two unknown parents,
    // while a and b each have one. No root decides an atom here.
    theory(
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::implies(2, 0),
            Node::implies(2, 1),
            Node::implies(3, 1),
            Node::implies(4, 0),
        ],
        vec![5, 6],
    )
}

fn tautology() -> Theory {
    theory(vec![Node::atom(0), Node::implies(0, 0)], vec![1])
}

fn permanent(theory: Theory) -> (Theory, Narrower) {
    let narrower = Narrower::new(&theory);
    (theory, narrower)
}

fn closed(
    conditions: &Conditions<(Theory, Narrower)>,
    limit: u64,
) -> (
    Result<Narrowing, Incomplete>,
    Entry<CandidateKnowledge>,
    RegionCounts,
    u64,
) {
    closed_with(&original(), &ChoiceHeads::default(), conditions, limit)
}

/// Narrow the open region under `original`, whose split ranks `choices` first,
/// and `conditions`.
fn closed_with(
    original: &Theory,
    choices: &ChoiceHeads,
    conditions: &Conditions<(Theory, Narrower)>,
    limit: u64,
) -> (
    Result<Narrowing, Incomplete>,
    Entry<CandidateKnowledge>,
    RegionCounts,
    u64,
) {
    let narrower = Narrower::new(original);
    let cancellation = Cancellation::default();
    let mut budget = budget(&cancellation, limit);
    let mut counts = RegionCounts::default();
    let mut entry = Entry::new(
        PartialInterpretation::all_open(3),
        CandidateKnowledge::default(),
    );
    let mut scratch = NarrowingScratch::default();
    // Preference accounting uses the measured policy independently of the
    // process environment; three open atoms are below its learned-search floor.
    scratch.set_small_policy(SmallPolicy::measured());
    let result = narrow(
        CandidateReading {
            original: OriginalSubject::new(original, None).with_choices(choices),
            narrower: &narrower,
            arithmetic: None,
            bound_learning: None,
        },
        conditions,
        &mut entry,
        &mut scratch,
        &mut budget,
        &mut counts,
        None,
    );
    (result, entry, counts, budget.statistics.work)
}

#[test]
fn the_original_theory_supplies_an_unrestricted_preference() {
    let (result, entry, _, _) = closed(&Conditions::default(), u64::MAX);
    assert_eq!(result.unwrap(), Narrowing::Fixed { changed: false });
    assert_eq!(entry.split_atom(), Some(1));
}

#[test]
fn original_degree_breaks_a_zero_score_bound_tie() {
    let conditions = Conditions {
        permanent: vec![permanent(prefer_c())],
        bound: Some(
            Bound::prepare(&tautology(), 1, u64::MAX, &crate::Cancellation::default()).unwrap(),
        ),
    };
    let (result, entry, _, _) = closed(&conditions, u64::MAX);
    assert_eq!(result.unwrap(), Narrowing::Fixed { changed: false });
    assert_eq!(entry.split_atom(), Some(1));
}

#[test]
fn the_latest_permanent_restriction_supplies_the_preference() {
    let conditions = Conditions {
        permanent: vec![permanent(prefer_c()), permanent(prefer_a())],
        bound: None,
    };
    let (result, entry, _, _) = closed(&conditions, u64::MAX);
    assert_eq!(result.unwrap(), Narrowing::Fixed { changed: false });
    assert_eq!(entry.split_atom(), Some(0));
}

#[test]
fn the_current_bound_supplies_the_preference() {
    // Each subject prefers a different atom, so this distinguishes every
    // branch of the bound/permanent/original policy.
    let conditions = Conditions {
        permanent: vec![permanent(prefer_a())],
        bound: Some(
            Bound::prepare(&prefer_c(), 1, u64::MAX, &crate::Cancellation::default()).unwrap(),
        ),
    };
    let (result, entry, _, _) = closed(&conditions, u64::MAX);
    assert_eq!(result.unwrap(), Narrowing::Fixed { changed: false });
    assert_eq!(entry.split_atom(), Some(2));
}

#[test]
fn a_restriction_still_propagates_before_split_selection() {
    let conditions = Conditions {
        permanent: vec![permanent(theory(vec![Node::atom(1)], vec![0]))],
        bound: None,
    };
    let (result, entry, _, _) = closed(&conditions, u64::MAX);
    assert_eq!(result.unwrap(), Narrowing::Fixed { changed: true });
    assert!(entry.region.is_held(1));
    assert!(
        entry
            .split_atom()
            .is_some_and(|atom| entry.region.is_open(atom))
    );
}

#[test]
fn joint_closure_charges_one_composed_preference_scan() {
    let original = original();
    let bound = tautology();
    let mut separate_work = 0;
    for subject in [&original, &bound] {
        let narrower = Narrower::new(subject);
        let attempt = narrower.narrow_known(
            OriginalSubject::new(subject, None),
            &mut PartialInterpretation::all_open(3),
            &mut narrower.knowledge(),
            &mut NarrowingScratch::default(),
            RegionLimits::default(),
            &Cancellation::default(),
        );
        let result = attempt.result.unwrap();
        let statistics = attempt.statistics;
        assert_eq!(result, Narrowing::Fixed { changed: false });
        separate_work += statistics.work;
    }
    let conditions = Conditions {
        permanent: vec![],
        bound: Some(Bound::prepare(&bound, 1, u64::MAX, &crate::Cancellation::default()).unwrap()),
    };
    let (result, _, counts, work) = closed(&conditions, u64::MAX);
    result.unwrap();
    assert_eq!(counts.work, work);
    // Separate narrowing reads three degrees per subject. The joint selector
    // reads both degrees for each of the same three open atoms. Propagation
    // itself spends the same prefix. The joint path additionally stages each
    // active restriction once, then spends one leaf dispatch and one read per
    // packed decision word before the measured policy declines this tiny region.
    // The pinned measured policy then checks completion adoption once in defers
    // and once in guide; both slots are empty, so each costs only its entry visit.
    // Derive that tariff from fixture geometry, not the completed work receipt.
    let leaf_eligibility = u64::try_from(conditions.iter().count()).unwrap()
        + 1
        + u64::try_from(original.atom_count().div_ceil(64)).unwrap();
    let completion_checks = 2;
    assert_eq!(work, separate_work + leaf_eligibility + completion_checks);
}

#[test]
fn a_selector_refusal_retains_the_shared_budget_prefix() {
    let conditions = Conditions::<(Theory, Narrower)>::default();
    let (result, _, complete, work) = closed(&conditions, u64::MAX);
    result.unwrap();
    assert_eq!(complete.work, work);
    // All three original atoms are still open. Refuse the final selector read.
    let (result, entry, incomplete, work) = closed(&conditions, work - 1);
    assert_eq!(result, Err(Incomplete::WorkLimit));
    assert_eq!(incomplete.work, complete.work - 1);
    assert_eq!(incomplete.work, work);
    assert_eq!(entry.region.open().collect::<Vec<_>>(), [0, 1, 2]);
    assert_eq!(
        entry.split_atom(),
        Some(2),
        "no partial preference is installed"
    );
}

#[test]
fn a_bound_selector_refusal_retains_the_shared_budget_prefix() {
    let conditions = Conditions {
        permanent: vec![],
        bound: Some(
            Bound::prepare(&tautology(), 1, u64::MAX, &crate::Cancellation::default()).unwrap(),
        ),
    };
    let (result, _, complete, work) = closed(&conditions, u64::MAX);
    result.unwrap();
    assert_eq!(complete.work, work);
    // The selected bound and original each supply one count per open atom.
    // Each cutoff is inside that final six-read scan; all subjects completed
    // propagation without ranking.
    for missing in 1..=6 {
        let (result, entry, prefix, work) = closed(&conditions, complete.work - missing);
        assert_eq!(result, Err(Incomplete::WorkLimit));
        assert_eq!(prefix.work, complete.work - missing);
        assert_eq!(prefix.work, work);
        assert_eq!(
            entry.split_atom(),
            Some(2),
            "no partial preference is installed"
        );
    }
}

fn choose_c() -> Theory {
    // `c ∨ ¬c` alone: c heads an atomic choice and no atom is decided.
    theory(
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::falsum(),
            Node::implies(2, 3),
            Node::or_pair([2, 4]),
        ],
        vec![5],
    )
}

/// The split of the open region under the choice theory and `conditions`,
/// with and without the original theory's choice heads.
fn composed_splits(conditions: &Conditions<(Theory, Narrower)>) -> (Option<usize>, Option<usize>) {
    let original = choose_c();
    let choices =
        zetesis_ferraris::producers(&original, RegionLimits::default(), &Cancellation::default())
            .unwrap()
            .choice_heads;
    let split = |choices: &ChoiceHeads| {
        let (result, entry, _, _) = closed_with(&original, choices, conditions, u64::MAX);
        assert_eq!(result.unwrap(), Narrowing::Fixed { changed: false });
        entry.split_atom()
    };
    (split(&choices), split(&ChoiceHeads::default()))
}

#[test]
fn original_choice_heads_outrank_a_restrictions_busier_atom() {
    let conditions = Conditions {
        permanent: vec![permanent(prefer_a())],
        bound: None,
    };
    // Without choices the restriction's counts select a; with them, c.
    assert_eq!(composed_splits(&conditions), (Some(2), Some(0)));
}

#[test]
fn original_choice_heads_outrank_a_bounds_busier_atom() {
    let conditions = Conditions {
        permanent: vec![],
        bound: Some(
            Bound::prepare(&prefer_a(), 1, u64::MAX, &crate::Cancellation::default()).unwrap(),
        ),
    };
    assert_eq!(composed_splits(&conditions), (Some(2), Some(0)));
}

#[test]
fn the_region_search_settles_the_choice_before_the_loop() {
    // Held branches come first. Splitting on the choice head finishes both
    // loop answers with a0 before either without it. The order of the two
    // loop alternatives is independent of this choice-priority proposition.
    let theory = crate::ferraris::fixtures::choice_beside_a_loop();
    let cancellation = Cancellation::default();
    let mut budget = budget(&cancellation, u64::MAX);
    let mut search = super::super::RegionSearch::new(
        crate::ferraris::regions::open(&theory, u64::MAX, LearningLimits::DEFAULT, &mut budget)
            .unwrap(),
        u64::MAX,
    )
    .unwrap();
    let mut owner = crate::ferraris::original_index::OriginalIndex::new(&theory, u64::MAX);
    let index = owner.ensure(&cancellation, |_| Ok(())).unwrap();
    let mut proposed = Vec::new();
    for _ in 0..2 {
        let leaf = search
            .propose(&theory, index, &mut budget, &mut None)
            .unwrap()
            .unwrap();
        proposed.push(leaf.atoms().collect::<Vec<_>>());
    }
    proposed.sort();
    assert_eq!(proposed, [vec![0, 1], vec![0, 2]]);
}

#[test]
fn active_restrictions_keep_primary_preference() {
    // Choices form b -> a -> c, opposing each restriction's preferred atom.
    let original = theory(
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::falsum(),
            Node::implies(0, 3),
            Node::or_pair([0, 4]),
            Node::implies(1, 3),
            Node::or_pair([1, 6]),
            Node::implies(2, 3),
            Node::or_pair([2, 8]),
            Node::implies(1, 5),
            Node::implies(0, 9),
        ],
        vec![7, 10, 11],
    );
    let cancellation = Cancellation::default();
    let mut opening = budget(&cancellation, u64::MAX);
    let opened =
        super::super::open(&original, u64::MAX, LearningLimits::DEFAULT, &mut opening).unwrap();
    assert!(
        opened
            .parts
            .subject(&original)
            .unwrap()
            .generator_order()
            .is_some()
    );
    let restriction = Conditions {
        permanent: vec![permanent(prefer_a())],
        bound: None,
    };
    let bound = Conditions {
        permanent: vec![permanent(prefer_a())],
        bound: Some(Bound::prepare(&prefer_c(), 1, u64::MAX, &cancellation).unwrap()),
    };
    let narrower = Narrower::new(&original);
    for (conditions, expected) in [(Conditions::default(), 1), (restriction, 0), (bound, 2)] {
        let mut entry = Entry::new(
            PartialInterpretation::all_open(3),
            CandidateKnowledge::default(),
        );
        let mut allowance = budget(&cancellation, u64::MAX);
        let result = narrow(
            opened.parts.reading(&original, &narrower).unwrap(),
            &conditions,
            &mut entry,
            &mut NarrowingScratch::default(),
            &mut allowance,
            &mut RegionCounts::default(),
            None,
        );
        assert_eq!(result.unwrap(), Narrowing::Fixed { changed: false });
        assert_eq!(entry.split_atom(), Some(expected));
    }
}

/// The split `reading`'s walk installs under `conditions` for the open region
/// of four atoms, or for that region with `decided` applied first.
fn installed_split(
    reading: CandidateReading<'_>,
    conditions: &Conditions<(Theory, Narrower)>,
    decided: Option<(usize, bool)>,
    cancellation: &Cancellation,
) -> Option<usize> {
    let mut region = PartialInterpretation::all_open(4);
    if let Some((atom, held)) = decided {
        assert!(if held {
            region.hold(atom)
        } else {
            region.cut(atom)
        });
    }
    let mut entry = Entry::new(region, CandidateKnowledge::default());
    let result = narrow(
        reading,
        conditions,
        &mut entry,
        &mut NarrowingScratch::default(),
        &mut budget(cancellation, u64::MAX),
        &mut RegionCounts::default(),
        None,
    );
    assert!(matches!(result.unwrap(), Narrowing::Fixed { .. }));
    entry.split_atom()
}

/// Four independent choices, and no answer set holds 0, 1 and 2 together.
fn constrained_choices() -> Theory {
    zetesis_theory_support::theories::theory(
        4,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::atom(3),
            Node::falsum(),
            Node::implies(0, 4),
            Node::or_pair([0, 5]),
            Node::implies(1, 4),
            Node::or_pair([1, 7]),
            Node::implies(2, 4),
            Node::or_pair([2, 9]),
            Node::implies(3, 4),
            Node::or_pair([3, 11]),
            Node::and_pair([1, 2]),
            Node::and_pair([0, 13]),
            Node::implies(14, 4),
        ],
        vec![6, 8, 10, 12, 15],
    )
}

#[test]
fn a_generator_order_reads_what_the_region_shortened() {
    // 3's component is the earliest, so the open region splits on it. With 0
    // held the constraint keeps two operands, and one of them comes first.
    let original = constrained_choices();
    let cancellation = Cancellation::default();
    let mut opening = budget(&cancellation, u64::MAX);
    let opened =
        super::super::open(&original, u64::MAX, LearningLimits::DEFAULT, &mut opening).unwrap();
    let narrower = Narrower::new(&original);
    let reading = opened.parts.reading(&original, &narrower).unwrap();
    assert!(reading.original.generator_order().is_some());
    let free = Conditions::default();
    assert_eq!(
        installed_split(reading, &free, None, &cancellation),
        Some(3)
    );
    assert_eq!(
        installed_split(reading, &free, Some((0, true)), &cancellation),
        Some(2)
    );
}

#[test]
fn a_restriction_ranks_by_its_own_degree_beside_a_shortened_chain() {
    // The restriction reads 3 in two implications that stay unknown and each
    // other atom in at most one, so it prefers 3. The original's constraint
    // is down to two operands with 0 held, which the restricted ranking does
    // not read.
    let original = constrained_choices();
    let restriction = zetesis_theory_support::theories::theory(
        4,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::atom(3),
            Node::implies(3, 1),
            Node::implies(3, 2),
            Node::implies(4, 2),
            Node::implies(5, 1),
        ],
        vec![6, 7],
    );
    let cancellation = Cancellation::default();
    let mut opening = budget(&cancellation, u64::MAX);
    let opened =
        super::super::open(&original, u64::MAX, LearningLimits::DEFAULT, &mut opening).unwrap();
    let narrower = Narrower::new(&original);
    let reading = opened.parts.reading(&original, &narrower).unwrap();
    let restricted = Conditions {
        permanent: vec![permanent(restriction)],
        bound: None,
    };
    assert_eq!(
        installed_split(reading, &restricted, Some((0, true)), &cancellation),
        Some(3)
    );
}

#[test]
fn a_walk_without_an_order_reads_what_the_region_shortened() {
    // `0 ∨ 1 ∨ 2`, and three implications from 3 that no root reads: 3 has
    // the most unknown parents, so the open region splits on it. With 0 cut
    // the disjunction keeps two operands, and the lower of them comes first.
    let original = zetesis_theory_support::theories::theory(
        4,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::atom(3),
            Node::or_pair([1, 2]),
            Node::or_pair([0, 4]),
            Node::implies(3, 0),
            Node::implies(3, 1),
            Node::implies(3, 2),
        ],
        vec![5],
    );
    let narrower = Narrower::new(&original);
    let choices = ChoiceHeads::default();
    let reading = CandidateReading {
        original: OriginalSubject::new(&original, None).with_choices(&choices),
        narrower: &narrower,
        arithmetic: None,
        bound_learning: None,
    };
    let cancellation = Cancellation::default();
    let free = Conditions::default();
    assert_eq!(
        installed_split(reading, &free, None, &cancellation),
        Some(3)
    );
    assert_eq!(
        installed_split(reading, &free, Some((0, false)), &cancellation),
        Some(1)
    );
}
