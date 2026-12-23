//! A region of candidates over a formula theory is narrowed by the theory's
//! readings: an impossible root refutes it, a sure body forces its head or
//! refutes a constraint, a unit root decides its one open atom, and an atom
//! no producer can support is cut. Every stable model of the region survives.

use std::collections::BTreeSet;

use zetesis_algebra::{Cancellation, Stop};
use zetesis_ferraris::{
    Interpretation, Limits, Narrower, Narrowing, NarrowingStatistics, Node, PartialInterpretation,
    Producers, RegionLimits, Theory, check, producers,
};
use zetesis_theory_support::theories::theory;

mod packed_knowledge;

/// One narrowing of a region with a fresh index of the theory and knowledge
/// of nothing: the root's narrowing, for one region.
fn narrow_fresh(
    theory: &Theory,
    producers: Option<&Producers>,
    region: &mut PartialInterpretation,
    limits: RegionLimits,
    cancellation: &Cancellation,
) -> Result<(Narrowing, NarrowingStatistics), Stop> {
    let narrower = Narrower::new(theory);
    let mut knowledge = narrower.knowledge();
    let attempt = narrower.narrow_known(
        zetesis_ferraris::OriginalSubject::new(theory, producers),
        region,
        &mut knowledge,
        &mut zetesis_ferraris::NarrowingScratch::default(),
        limits,
        cancellation,
    );
    attempt.result.map(|outcome| (outcome, attempt.statistics))
}

/// The stable models of a small theory, as masks over its atoms.
fn stable_models(theory: &Theory) -> BTreeSet<usize> {
    let atoms = theory.atom_count();
    assert!(atoms <= 8);
    (0..1usize << atoms)
        .filter(|mask| {
            let candidate =
                Interpretation::new(theory, (0..atoms).filter(|a| mask & (1 << a) != 0)).unwrap();
            check(
                theory,
                &candidate,
                Limits::default(),
                &Cancellation::default(),
            )
            .unwrap()
            .accepted()
        })
        .collect()
}

/// The region of `theory` that holds `held` and cuts `cut`.
pub(super) fn region(theory: &Theory, held: &[usize], cut: &[usize]) -> PartialInterpretation {
    let mut region = PartialInterpretation::new(theory.atom_count());
    for &atom in held {
        assert!(region.assign(atom, true));
    }
    for &atom in cut {
        assert!(region.assign(atom, false));
    }
    region
}

fn narrowed(theory: &Theory, region: &mut PartialInterpretation) -> Narrowing {
    let extracted = producers(theory, RegionLimits::default(), &Cancellation::default()).unwrap();
    narrow_fresh(
        theory,
        extracted.producers.as_ref(),
        region,
        RegionLimits::default(),
        &Cancellation::default(),
    )
    .unwrap()
    .0
}

/// Every stable model inside a region lies inside its narrowing, and a
/// refuted region holds none: checked over every region of a small theory.
fn narrowing_keeps_every_stable_model(theory: &Theory) {
    let atoms = theory.atom_count();
    let models = stable_models(theory);
    let regions = 3usize.pow(u32::try_from(atoms).unwrap());
    for code in 0..regions {
        let mut region = PartialInterpretation::new(theory.atom_count());
        let mut digits = code;
        for atom in 0..atoms {
            match digits % 3 {
                1 => assert!(region.assign(atom, true)),
                2 => assert!(region.assign(atom, false)),
                _ => {}
            }
            digits /= 3;
        }
        let inside: Vec<usize> = models
            .iter()
            .copied()
            .filter(|mask| {
                (0..atoms).all(|a| {
                    let present = mask & (1 << a) != 0;
                    (present || !region.is_true(a)) && (!present || !region.is_false(a))
                })
            })
            .collect();
        match narrowed(theory, &mut region) {
            Narrowing::Inconsistent => {
                assert!(inside.is_empty(), "region {code} refuted with {inside:?}");
            }
            Narrowing::Fixed { .. } => {
                for mask in inside {
                    for a in 0..atoms {
                        let present = mask & (1 << a) != 0;
                        assert!(
                            present || !region.is_true(a),
                            "region {code} holds {a} against {mask:b}"
                        );
                        assert!(
                            !present || !region.is_false(a),
                            "region {code} cuts {a} against {mask:b}"
                        );
                    }
                }
            }
        }
    }
}

/// d. p | q :- d.  r :- not p.  :- q, r.
fn disjunctive() -> Theory {
    let (d, p, q, r) = (0, 1, 2, 3);
    let nodes = vec![
        Node::atom(d),          // 0
        Node::atom(p),          // 1
        Node::atom(q),          // 2
        Node::or_pair([1, 2]),  // 3: p | q
        Node::implies(0, 3),    // 4: d -> p | q
        Node::falsum(),         // 5
        Node::implies(1, 5),    // 6: not p
        Node::atom(r),          // 7
        Node::implies(6, 7),    // 8: not p -> r
        Node::and_pair([2, 7]), // 9: q & r
        Node::implies(9, 5),    // 10: :- q, r
    ];
    theory(4, nodes, vec![0, 4, 8, 10])
}

#[test]
fn an_impossible_root_refutes_the_region() {
    let t = theory(1, vec![Node::atom(0)], vec![0]);
    let mut cut = region(&t, &[], &[0]);
    assert!(matches!(narrowed(&t, &mut cut), Narrowing::Inconsistent));
    let mut open = region(&t, &[], &[]);
    assert!(matches!(
        narrowed(&t, &mut open),
        Narrowing::Fixed { changed: true }
    ));
    assert!(open.is_true(0), "the fact is forced");
}

/// d. p :- d. :- p, s.
fn derived_head_under_a_constraint() -> Theory {
    let nodes = vec![
        Node::atom(0),          // d
        Node::atom(1),          // p
        Node::implies(0, 1),    // d -> p
        Node::atom(2),          // s
        Node::and_pair([1, 3]), // p & s
        Node::falsum(),
        Node::implies(4, 5), // :- p, s
    ];
    theory(3, nodes, vec![0, 2, 6])
}

#[test]
fn a_sure_body_forces_its_head() {
    let t = derived_head_under_a_constraint();
    let mut open = region(&t, &[], &[]);
    assert!(matches!(
        narrowed(&t, &mut open),
        Narrowing::Fixed { changed: true }
    ));
    assert!(open.is_true(0) && open.is_true(1));
}

#[test]
fn a_constraint_with_one_open_atom_cuts_it() {
    // With p forced, the constraint's only open atom is s.
    let t = derived_head_under_a_constraint();
    let mut open = region(&t, &[], &[]);
    narrowed(&t, &mut open);
    assert!(open.is_false(2));
}

#[test]
fn a_constraint_whose_body_is_sure_refutes_the_region() {
    // With s held, p is forced and the constraint fires.
    let t = derived_head_under_a_constraint();
    let mut held = region(&t, &[2], &[]);
    assert!(matches!(narrowed(&t, &mut held), Narrowing::Inconsistent));
}

#[test]
fn a_unit_root_decides_its_one_open_atom() {
    // a | b with a cut forces b; a held decides nothing more about b by the
    // readings alone, so the support rule, which would cut b, is withheld.
    let nodes = vec![Node::atom(0), Node::atom(1), Node::or_pair([0, 1])];
    let t = theory(2, nodes, vec![2]);
    let by_readings = |region: &mut PartialInterpretation| {
        narrow_fresh(
            &t,
            None,
            region,
            RegionLimits::default(),
            &Cancellation::default(),
        )
        .unwrap()
        .0
    };
    let mut cut = region(&t, &[], &[0]);
    assert!(matches!(
        by_readings(&mut cut),
        Narrowing::Fixed { changed: true }
    ));
    assert!(cut.is_true(1));
    let mut held = region(&t, &[0], &[]);
    assert!(matches!(
        by_readings(&mut held),
        Narrowing::Fixed { changed: false }
    ));
    assert!(held.is_undefined(1));
}

#[test]
fn an_atom_no_producer_can_support_is_cut() {
    let t = disjunctive();
    // p held: q's only producer has another head held, so q is cut, and
    // then r is forced by nothing, since not p is impossible: r is cut too.
    let mut held = region(&t, &[1], &[]);
    assert!(matches!(
        narrowed(&t, &mut held),
        Narrowing::Fixed { changed: true }
    ));
    assert!(held.is_false(2), "q is unsupported");
    assert!(held.is_false(3), "r's only producer has an impossible body");
    // p cut: q is forced by the unit disjunction, r by its sure body, and
    // the constraint :- q, r then refutes the region.
    let mut cut = region(&t, &[], &[1]);
    assert!(matches!(narrowed(&t, &mut cut), Narrowing::Inconsistent));
}

#[test]
fn a_choice_is_supported_by_its_body_alone() {
    // b.  {a} :- b, written a | not a <- b.
    let nodes = vec![
        Node::atom(0), // b
        Node::atom(1), // a
        Node::falsum(),
        Node::implies(1, 2),   // not a
        Node::or_pair([1, 3]), // a | not a
        Node::implies(0, 4),   // b -> (a | not a)
    ];
    let t = theory(2, nodes, vec![0, 5]);
    let mut open = region(&t, &[], &[]);
    narrowed(&t, &mut open);
    assert!(open.is_true(0) && open.is_undefined(1));
    let mut cut = region(&t, &[], &[0]);
    assert!(
        matches!(narrowed(&t, &mut cut), Narrowing::Inconsistent),
        "b is a fact"
    );
}

#[test]
fn outside_the_producer_fragment_the_readings_still_narrow() {
    // p | (q & r): no producer shape, so no support cut; with q cut the
    // root is a unit on p and forces it.
    let nodes = vec![
        Node::atom(0),
        Node::atom(1),
        Node::atom(2),
        Node::and_pair([1, 2]),
        Node::or_pair([0, 3]),
    ];
    let t = theory(3, nodes, vec![4]);
    assert!(
        producers(&t, RegionLimits::default(), &Cancellation::default())
            .unwrap()
            .producers
            .is_none()
    );
    let mut cut = region(&t, &[], &[1]);
    narrowed(&t, &mut cut);
    assert!(cut.is_true(0));
}

#[test]
fn narrowing_keeps_every_stable_model_of_every_region() {
    narrowing_keeps_every_stable_model(&disjunctive());
    // p :- not q. q :- not p. r :- p, not s. s :- t.
    let nodes = vec![
        Node::atom(0),          // p
        Node::atom(1),          // q
        Node::falsum(),         // 2
        Node::implies(1, 2),    // 3: not q
        Node::implies(3, 0),    // 4: not q -> p
        Node::implies(0, 2),    // 5: not p
        Node::implies(5, 1),    // 6: not p -> q
        Node::atom(2),          // 7: r
        Node::atom(3),          // 8: s
        Node::implies(8, 2),    // 9: not s
        Node::and_pair([0, 9]), // 10: p & not s
        Node::implies(10, 7),   // 11: -> r
        Node::atom(4),          // 12: t
        Node::implies(12, 8),   // 13: t -> s
    ];
    narrowing_keeps_every_stable_model(&theory(5, nodes, vec![4, 6, 11, 13]));
}

#[test]
fn the_leaves_of_the_region_tree_are_the_stable_models() {
    fn leaves(theory: &Theory, mut region: PartialInterpretation, found: &mut Vec<usize>) {
        if matches!(narrowed(theory, &mut region), Narrowing::Inconsistent) {
            return;
        }
        match region.highest_open() {
            None => {
                let mask: usize = (0..theory.atom_count())
                    .filter(|&a| region.is_true(a))
                    .map(|a| 1 << a)
                    .sum();
                let candidate = Interpretation::new(
                    theory,
                    (0..theory.atom_count()).filter(|a| mask & (1 << a) != 0),
                )
                .unwrap();
                if check(
                    theory,
                    &candidate,
                    Limits::default(),
                    &Cancellation::default(),
                )
                .unwrap()
                .accepted()
                {
                    found.push(mask);
                }
            }
            Some(atom) => {
                let (cut, held) = region.choose(atom);
                leaves(theory, cut, found);
                leaves(theory, held, found);
            }
        }
    }
    let t = disjunctive();
    let mut found = Vec::new();
    leaves(&t, PartialInterpretation::new(t.atom_count()), &mut found);
    assert_eq!(
        found.iter().copied().collect::<BTreeSet<_>>(),
        stable_models(&t)
    );
    assert_eq!(found.len(), stable_models(&t).len(), "each answer once");
}

#[test]
fn a_held_atom_no_producer_can_support_refutes_the_region() {
    // d.  p | q <- d.  r <- not p.  :- q, r.  With r held: q is cut by the
    // constraint, p is forced by the disjunction, and r's only producer then
    // has an impossible body, so the held r refutes the region.
    let nodes = vec![
        Node::atom(0),          // d
        Node::atom(1),          // p
        Node::atom(2),          // q
        Node::atom(3),          // r
        Node::or_pair([1, 2]),  // p | q
        Node::implies(0, 4),    // d -> p | q
        Node::falsum(),         // 6
        Node::implies(1, 6),    // not p
        Node::implies(7, 3),    // not p -> r
        Node::and_pair([2, 3]), // q & r
        Node::implies(9, 6),    // :- q, r
    ];
    let t = theory(4, nodes, vec![0, 5, 8, 10]);
    let mut held = region(&t, &[3], &[]);
    assert!(matches!(narrowed(&t, &mut held), Narrowing::Inconsistent));
    narrowing_keeps_every_stable_model(&t);
}

#[test]
fn a_disjunction_whose_one_side_is_impossible_holds_the_other_sides_atoms() {
    // (a & b) | (c & d) with a cut: the left side is impossible, so the
    // disjunction known to hold forces the right side, a conjunction known
    // to hold, which holds both its atoms.
    let nodes = vec![
        Node::atom(0),
        Node::atom(1),
        Node::atom(2),
        Node::atom(3),
        Node::and_pair([0, 1]),
        Node::and_pair([2, 3]),
        Node::or_pair([4, 5]),
    ];
    let t = theory(4, nodes, vec![6]);
    let mut cut = region(&t, &[], &[0]);
    assert!(matches!(
        narrowed(&t, &mut cut),
        Narrowing::Fixed { changed: true }
    ));
    assert!(cut.is_true(2) && cut.is_true(3));
    assert!(
        cut.is_undefined(1),
        "the impossible side decides nothing about its other atom"
    );
    narrowing_keeps_every_stable_model(&t);
}

#[test]
fn a_failing_consequent_teaches_the_antecedent_to_fail() {
    // (a & b) -> c with c cut and a held: b is cut. Producers are withheld,
    // since a has none and the support cut would refute the region first.
    let nodes = vec![
        Node::atom(0),
        Node::atom(1),
        Node::atom(2),
        Node::and_pair([0, 1]),
        Node::implies(3, 2),
    ];
    let t = theory(3, nodes, vec![4]);
    let mut region = region(&t, &[0], &[2]);
    let (outcome, _) = narrow_fresh(
        &t,
        None,
        &mut region,
        RegionLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    assert!(matches!(outcome, Narrowing::Fixed { changed: true }));
    assert!(region.is_false(1));
    narrowing_keeps_every_stable_model(&t);
}

#[test]
fn a_held_atom_with_one_producer_left_demands_its_body() {
    // {a}. {b}. c :- a. c :- b, d.  With c held and a cut, the only producer
    // left for c is the second rule, so b and d are held.
    let nodes = vec![
        Node::atom(0),          // a
        Node::atom(1),          // b
        Node::atom(2),          // c
        Node::atom(3),          // d
        Node::falsum(),         // 4
        Node::implies(0, 4),    // not a
        Node::or_pair([0, 5]),  // a | not a
        Node::implies(1, 4),    // not b
        Node::or_pair([1, 7]),  // b | not b
        Node::implies(0, 2),    // a -> c
        Node::and_pair([1, 3]), // b & d
        Node::implies(10, 2),   // b & d -> c
        Node::implies(3, 4),    // not d
        Node::or_pair([3, 12]), // d | not d
    ];
    let t = theory(4, nodes, vec![6, 8, 9, 11, 13]);
    let mut region = region(&t, &[2], &[0]);
    assert!(matches!(
        narrowed(&t, &mut region),
        Narrowing::Fixed { changed: true }
    ));
    assert!(region.is_true(1) && region.is_true(3));
    narrowing_keeps_every_stable_model(&t);
}

/// Walking the tree with knowledge carried from parent to child decides
/// every region exactly as a fresh narrowing of that region does, and
/// reaches the same leaves: the knowledge of a region holds in every
/// region inside it.
#[test]
fn a_clause_of_three_literals_forces_its_last_open_one() {
    // a | b | c, admitted as a chain of two disjunctions; with a and b cut
    // the chain's one open operand is forced, and with all three cut the
    // region is refuted, through the chain rules (`disj_chain_unit`,
    // `disj_chain_never`) rather than a walk of the chain.
    let nodes = vec![
        Node::atom(0),
        Node::atom(1),
        Node::atom(2),
        Node::or_pair([1, 2]),
        Node::or_pair([0, 3]),
    ];
    let t = theory(3, nodes, vec![4]);
    let by_readings = |region: &mut PartialInterpretation| {
        narrow_fresh(
            &t,
            None,
            region,
            RegionLimits::default(),
            &Cancellation::default(),
        )
        .unwrap()
        .0
    };
    let mut two_cut = region(&t, &[], &[0, 1]);
    assert!(matches!(
        by_readings(&mut two_cut),
        Narrowing::Fixed { changed: true }
    ));
    assert!(two_cut.is_true(2));
    let mut one_cut = region(&t, &[], &[1]);
    assert!(matches!(
        by_readings(&mut one_cut),
        Narrowing::Fixed { changed: false }
    ));
    assert!(one_cut.is_undefined(0) && one_cut.is_undefined(2));
    let mut all_cut = region(&t, &[], &[0, 1, 2]);
    assert!(matches!(by_readings(&mut all_cut), Narrowing::Inconsistent));
}

#[test]
fn a_node_reached_on_both_sides_of_a_chain_is_one_operand() {
    // a | (a | b): a is an operand of the outer disjunction and of the inner
    // one it absorbs, one node of the DAG, so the chain has the operands
    // {a, b} and fails when both fail; counted twice it never would.
    let nodes = vec![
        Node::atom(0),
        Node::atom(1),
        Node::or_pair([0, 1]),
        Node::or_pair([0, 2]),
    ];
    let t = theory(2, nodes, vec![3]);
    let mut both_cut = region(&t, &[], &[0, 1]);
    assert!(matches!(
        narrow_fresh(
            &t,
            None,
            &mut both_cut,
            RegionLimits::default(),
            &Cancellation::default()
        )
        .unwrap()
        .0,
        Narrowing::Inconsistent
    ));
    let mut a_cut = region(&t, &[], &[0]);
    assert!(matches!(
        narrow_fresh(
            &t,
            None,
            &mut a_cut,
            RegionLimits::default(),
            &Cancellation::default()
        )
        .unwrap()
        .0,
        Narrowing::Fixed { changed: true }
    ));
    assert!(a_cut.is_true(1));
}

#[test]
fn a_subformula_shared_by_two_parents_serves_both_as_one_operand() {
    // (a | b) is an operand of both a | b | c and of the constraint
    // :- (a | b), d, so it is a chain of its own rather than absorbed: with
    // c cut the first root forces a | b, which then cuts d.
    let nodes = vec![
        Node::atom(0),          // a
        Node::atom(1),          // b
        Node::or_pair([0, 1]),  // 2: a | b, shared
        Node::atom(2),          // c
        Node::or_pair([2, 3]),  // 4: (a | b) | c
        Node::atom(3),          // d
        Node::and_pair([2, 5]), // 6: (a | b) & d
        Node::falsum(),         // 7
        Node::implies(6, 7),    // 8: :- (a | b), d
    ];
    let t = theory(4, nodes, vec![4, 8]);
    let mut cut_c = region(&t, &[], &[2]);
    assert!(matches!(
        narrow_fresh(
            &t,
            None,
            &mut cut_c,
            RegionLimits::default(),
            &Cancellation::default()
        )
        .unwrap()
        .0,
        Narrowing::Fixed { changed: true }
    ));
    assert!(
        cut_c.is_false(3),
        "the shared disjunction holds, so d is cut"
    );
    assert!(cut_c.is_undefined(0) && cut_c.is_undefined(1));
    narrowing_keeps_every_stable_model(&t);
}

#[test]
fn a_frozen_mask_on_a_chain_node_reads_as_its_operands_masks() {
    // Under the candidate {c}, the inner disjunction b | c of a | (b | c)
    // holds, and under {a} it fails together with both its operands: the
    // frozen reading of the chain is the reading of its operands' masks,
    // so the subsets of {a} keep a forced and those of {c} keep c forced.
    let nodes = vec![
        Node::atom(0),
        Node::atom(1),
        Node::atom(2),
        Node::or_pair([1, 2]),
        Node::or_pair([0, 3]),
    ];
    let t = theory(3, nodes, vec![4]);
    let narrower = Narrower::new(&t);
    for (candidate, forced) in [(vec![0], 0), (vec![2], 2)] {
        let interpretation = Interpretation::new(&t, candidate.iter().copied()).unwrap();
        let mut workspace = zetesis_ferraris::EvaluationWorkspace::default();
        let attempt = workspace.evaluate(
            &interpretation,
            zetesis_ferraris::EvaluationLimits::default(),
            &Cancellation::default(),
        );
        let evaluation = attempt.result.unwrap();
        let truth = evaluation.truth();
        let mut subsets = PartialInterpretation::new(3);
        for atom in (0..3).filter(|atom| !candidate.contains(atom)) {
            subsets.assign(atom, false);
        }
        let narrowing = narrower
            .narrow_frozen_known(
                zetesis_ferraris::FrozenSubject::new(&t, truth),
                &mut subsets,
                &mut narrower.frozen_knowledge(),
                &mut zetesis_ferraris::NarrowingScratch::default(),
                RegionLimits::default(),
                &Cancellation::default(),
            )
            .result
            .unwrap();
        assert!(matches!(narrowing, Narrowing::Fixed { changed: true }));
        assert!(subsets.is_true(forced), "candidate {candidate:?}");
    }
}

#[test]
fn carried_knowledge_narrows_every_region_as_a_fresh_narrowing_does() {
    for t in [disjunctive(), {
        // p :- not q. q :- not p. r :- p, not s. s :- t. {t}.
        let nodes = vec![
            Node::atom(0),           // p
            Node::atom(1),           // q
            Node::falsum(),          // 2
            Node::implies(1, 2),     // not q
            Node::implies(3, 0),     // not q -> p
            Node::implies(0, 2),     // not p
            Node::implies(5, 1),     // not p -> q
            Node::atom(2),           // r
            Node::atom(3),           // s
            Node::implies(8, 2),     // not s
            Node::and_pair([0, 9]),  // p & not s
            Node::implies(10, 7),    // -> r
            Node::atom(4),           // t
            Node::implies(12, 8),    // t -> s
            Node::implies(12, 2),    // not t
            Node::or_pair([12, 14]), // t | not t
        ];
        theory(5, nodes, vec![4, 6, 11, 13, 15])
    }] {
        let narrower = Narrower::new(&t);
        let extracted = producers(&t, RegionLimits::default(), &Cancellation::default()).unwrap();
        let producers = extracted.producers.as_ref();
        let mut stack = vec![(
            PartialInterpretation::new(t.atom_count()),
            narrower.knowledge(),
        )];
        let mut leaves = 0;
        while let Some((mut carried, mut knowledge)) = stack.pop() {
            let mut fresh = carried.clone();
            let from_fresh = narrower
                .narrow_known(
                    zetesis_ferraris::OriginalSubject::new(&t, producers),
                    &mut fresh,
                    &mut narrower.knowledge(),
                    &mut zetesis_ferraris::NarrowingScratch::default(),
                    RegionLimits::default(),
                    &Cancellation::default(),
                )
                .result
                .unwrap();
            let from_carried = narrower
                .narrow_known(
                    zetesis_ferraris::OriginalSubject::new(&t, producers),
                    &mut carried,
                    &mut knowledge,
                    &mut zetesis_ferraris::NarrowingScratch::default(),
                    RegionLimits::default(),
                    &Cancellation::default(),
                )
                .result
                .unwrap();
            assert_eq!(
                matches!(from_fresh, Narrowing::Inconsistent),
                matches!(from_carried, Narrowing::Inconsistent)
            );
            if matches!(from_fresh, Narrowing::Inconsistent) {
                continue;
            }
            for atom in 0..t.atom_count() {
                assert_eq!(fresh.value(atom), carried.value(atom), "atom {atom}");
            }
            match carried.highest_open() {
                None => leaves += 1,
                Some(atom) => {
                    let (cut, held) = carried.choose(atom);
                    stack.push((held, knowledge.clone()));
                    stack.push((cut, knowledge));
                }
            }
        }
        assert_eq!(leaves, stable_models(&t).len());
    }
}

#[test]
fn holding_an_atom_without_producers_rechecks_no_support() {
    // One root atom, narrowed without producers: the root is learned and
    // revisited, which holds its atom. That is the one propagation; without
    // producers there is no support to recheck, so none is queued.
    let t = theory(1, vec![Node::atom(0)], vec![0]);
    let mut region = PartialInterpretation::new(1);
    let (narrowing, statistics) = narrow_fresh(
        &t,
        None,
        &mut region,
        RegionLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    assert!(matches!(narrowing, Narrowing::Fixed { changed: true }));
    assert!(region.is_true(0));
    assert_eq!(statistics.propagations, 1);
}

#[test]
fn an_implication_from_an_atom_to_itself_is_one_parent_of_the_atom() {
    // a -> a: the implication is one parent of a's node, counted once in
    // the split ranking and taken off once when the node is revisited; the
    // root holds and decides nothing, so a stays the atom to split on.
    let t = theory(1, vec![Node::atom(0), Node::implies(0, 0)], vec![1]);
    let narrower = Narrower::new(&t);
    let mut knowledge = narrower.knowledge();
    let mut region = PartialInterpretation::new(1);
    let attempt = narrower.narrow_known(
        zetesis_ferraris::OriginalSubject::new(&t, None),
        &mut region,
        &mut knowledge,
        &mut zetesis_ferraris::NarrowingScratch::default(),
        RegionLimits::default(),
        &Cancellation::default(),
    );
    let narrowing = attempt.result.unwrap();
    assert!(matches!(narrowing, Narrowing::Fixed { changed: false }));
    let mut entry = zetesis_algebra::partial_interpretation::Pending::new(region, ());
    if let Some(atom) = attempt.preferred {
        entry.prefer(atom);
    }
    assert_eq!(entry.split_atom(), Some(0));
}

#[test]
fn every_propagation_event_is_charged_work() {
    // The disjunctive theory narrows by several propagations, each a node
    // revisited or a support rechecked, and each reads at least one node:
    // the work spent bounds the events, so a work ceiling below the events
    // stops the narrowing with the work stop. The work ceiling is the one
    // ceiling a narrowing needs.
    let t = disjunctive();
    let extracted = producers(&t, RegionLimits::default(), &Cancellation::default()).unwrap();
    let mut region = PartialInterpretation::new(4);
    let (_, statistics) = narrow_fresh(
        &t,
        extracted.producers.as_ref(),
        &mut region,
        RegionLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    assert!(statistics.propagations > 1);
    assert!(statistics.propagations <= statistics.work);
    let mut region = PartialInterpretation::new(4);
    let stopped = narrow_fresh(
        &t,
        extracted.producers.as_ref(),
        &mut region,
        RegionLimits {
            max_work: statistics.propagations - 1,
        },
        &Cancellation::default(),
    );
    assert!(matches!(stopped, Err(Stop::WorkLimit)));
}

#[test]
fn a_same_connective_node_reached_on_both_sides_is_absorbed_once() {
    // Or(Or(⊥, ⊥), Or(⊥, ⊥)) with the inner disjunction one node reached
    // through both sides of the root: the root's chain has the one operand
    // ⊥ and reads never, so a root over it refutes every region. Read with
    // the inner node as a second, opaque operand, the chain would wait for
    // knowledge of a node that has none and never refute.
    let t = theory(
        0,
        vec![Node::falsum(), Node::or_pair([0, 0]), Node::or_pair([1, 1])],
        vec![2],
    );
    let mut region = PartialInterpretation::new(0);
    let (narrowing, _) = narrow_fresh(
        &t,
        None,
        &mut region,
        RegionLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    assert!(matches!(narrowing, Narrowing::Inconsistent));
    // The same shape over an atom forces the atom: the root holds, so its
    // one operand does.
    let t = theory(
        1,
        vec![Node::atom(0), Node::or_pair([0, 0]), Node::or_pair([1, 1])],
        vec![2],
    );
    let mut region = PartialInterpretation::new(1);
    let (narrowing, _) = narrow_fresh(
        &t,
        None,
        &mut region,
        RegionLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    assert!(matches!(narrowing, Narrowing::Fixed { changed: true }));
    assert!(region.is_true(0));
}

fn guarded_binary_conflict() -> Theory {
    // Holding a (atom 2) makes these four binary clauses jointly inconsistent;
    // individually none is unit. Classical Boolean closure leaves x/y open.
    theory(
        3,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::falsum(),
            Node::implies(0, 3),
            Node::implies(1, 3),
            Node::or_pair([0, 1]),
            Node::or_pair([4, 1]),
            Node::or_pair([0, 5]),
            Node::or_pair([4, 5]),
            Node::implies(2, 6),
            Node::implies(2, 7),
            Node::implies(2, 8),
            Node::implies(2, 9),
        ],
        vec![10, 11, 12, 13],
    )
}

#[test]
fn specialized_cores_do_not_cross_theory_instances() {
    use zetesis_ferraris::{NarrowingScratch, OriginalSubject, SmallNarrowing, SmallPolicy};
    let old = guarded_binary_conflict();
    let new = theory(
        3,
        vec![Node::atom(0), Node::atom(1), Node::atom(2)],
        vec![2],
    );
    let cancellation = Cancellation::default();
    let policy = SmallPolicy::parse("learn=3,conflicts=1000");
    let mut scratch = NarrowingScratch::default();
    scratch.set_small_policy(policy);
    let mut first = region(&old, &[2], &[]);
    assert!(matches!(
        narrow_fresh(
            &old,
            None,
            &mut first,
            RegionLimits::default(),
            &cancellation
        )
        .unwrap()
        .0,
        Narrowing::Fixed { .. }
    ));
    assert!(matches!(
        OriginalSubject::new(&old, None)
            .narrow_small(
                &first,
                &mut scratch,
                &[],
                RegionLimits::default(),
                &cancellation
            )
            .result
            .unwrap(),
        SmallNarrowing::Refuted(_)
    ));
    let learned = scratch.small_statistics();
    assert!(learned.core_width > 0);
    assert!(matches!(
        OriginalSubject::new(&old, None)
            .narrow_small(
                &first,
                &mut scratch,
                &[],
                RegionLimits::default(),
                &cancellation,
            )
            .result
            .unwrap(),
        SmallNarrowing::Refuted(_)
    ));
    assert_eq!(scratch.small_statistics().core_hits, learned.core_hits + 1);
    let mut second = region(&new, &[2], &[]);
    assert!(matches!(
        narrow_fresh(
            &new,
            None,
            &mut second,
            RegionLimits::default(),
            &cancellation
        )
        .unwrap()
        .0,
        Narrowing::Fixed { .. }
    ));
    assert!(stable_models(&new).contains(&4));
    let reused = OriginalSubject::new(&new, None)
        .narrow_small(
            &second,
            &mut scratch,
            &[],
            RegionLimits::default(),
            &cancellation,
        )
        .result
        .unwrap();
    let mut fresh = NarrowingScratch::default();
    fresh.set_small_policy(policy);
    let reference = OriginalSubject::new(&new, None)
        .narrow_small(
            &second,
            &mut fresh,
            &[],
            RegionLimits::default(),
            &cancellation,
        )
        .result
        .unwrap();
    assert_eq!(reused, reference);
    assert!(!matches!(reused, SmallNarrowing::Refuted(_)));
}

/// A theory of `atoms` unconstrained atoms: with no producers and no roots,
/// the all-open region is closed by general narrowing.
fn unconstrained(atoms: usize) -> Theory {
    theory(atoms, (0..atoms).map(Node::atom).collect(), vec![])
}

#[test]
fn learned_search_reads_the_first_region_offered() {
    use zetesis_ferraris::{NarrowingScratch, OriginalSubject, SmallPolicy};
    let policy = SmallPolicy::measured();
    let subject = unconstrained(policy.learn_from);
    let mut scratch = NarrowingScratch::default();
    scratch.set_small_policy(policy);
    scratch.designate_small_walker(true);
    let attempt = OriginalSubject::new(&subject, None).narrow_small(
        &PartialInterpretation::new(subject.atom_count()),
        &mut scratch,
        &[],
        RegionLimits::default(),
        &Cancellation::default(),
    );
    assert!(attempt.result.is_ok());
    assert_eq!(scratch.small_statistics().learned, 1);
}

/// Four binary clauses have no joint completion, but their closure is not unit.
fn small_unsatisfiable_subject() -> (Theory, PartialInterpretation) {
    let theory = theory(
        3,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::falsum(),
            Node::implies(0, 3),
            Node::implies(1, 3),
            Node::or_pair([0, 1]),
            Node::or_pair([4, 1]),
            Node::or_pair([0, 5]),
            Node::or_pair([4, 5]),
            Node::implies(2, 6),
            Node::implies(2, 7),
            Node::implies(2, 8),
            Node::implies(2, 9),
        ],
        vec![10, 11, 12, 13],
    );
    let mut region = region(&theory, &[2], &[]);
    assert!(matches!(
        narrow_fresh(
            &theory,
            None,
            &mut region,
            RegionLimits::default(),
            &Cancellation::default()
        )
        .unwrap()
        .0,
        Narrowing::Fixed { .. }
    ));
    assert!(!stable_models(&theory).iter().any(|bits| bits & 4 != 0));
    (theory, region)
}

#[test]
fn specialized_narrowing_retains_failed_work_and_reuses_interrupted_scratch() {
    use zetesis_ferraris::{NarrowingScratch, OriginalSubject, SmallNarrowing, SmallPolicy};
    let (theory, region) = small_unsatisfiable_subject();
    for policy in ["enumerate=3", "learn=3,conflicts=1000", "probe=3"] {
        let policy = SmallPolicy::parse(policy);
        let fresh = || {
            let mut scratch = NarrowingScratch::default();
            scratch.set_small_policy(policy);
            scratch
        };
        let subject = OriginalSubject::new(&theory, None);
        let cancellation = Cancellation::default();
        let completed = subject.narrow_small(
            &region,
            &mut fresh(),
            &[],
            RegionLimits::default(),
            &cancellation,
        );
        assert!(matches!(completed.result, Ok(SmallNarrowing::Refuted(_))));
        assert!(completed.charged > 10);
        // Each prefix is independently bounded, including shape, propagation,
        // and the last read before the complete refutation is published.
        for maximum in [0, 1, 2, 10, completed.charged - 1] {
            let mut scratch = fresh();
            let refused = subject.narrow_small(
                &region,
                &mut scratch,
                &[],
                RegionLimits { max_work: maximum },
                &cancellation,
            );
            assert_eq!(refused.result, Err(Stop::WorkLimit));
            assert_eq!(refused.charged, maximum);
            let retry = subject.narrow_small(
                &region,
                &mut scratch,
                &[],
                RegionLimits::default(),
                &cancellation,
            );
            assert_eq!(retry.result, completed.result);
        }
        let exact = subject.narrow_small(
            &region,
            &mut fresh(),
            &[],
            RegionLimits {
                max_work: completed.charged,
            },
            &cancellation,
        );
        assert_eq!(exact.result, completed.result);
        assert_eq!(exact.charged, completed.charged);
    }
}

#[test]
fn specialized_narrowing_observes_initial_control_without_work() {
    use zetesis_ferraris::{NarrowingScratch, OriginalSubject, SmallPolicy};
    let (theory, region) = small_unsatisfiable_subject();
    for policy in ["enumerate=3", "learn=3,conflicts=1000", "probe=3"] {
        let mut scratch = NarrowingScratch::default();
        scratch.set_small_policy(SmallPolicy::parse(policy));
        let cancellation = Cancellation::default();
        cancellation.cancel();
        let attempt = OriginalSubject::new(&theory, None).narrow_small(
            &region,
            &mut scratch,
            &[],
            RegionLimits::default(),
            &cancellation,
        );
        assert_eq!(attempt.result, Err(Stop::Cancelled));
        assert_eq!(attempt.charged, 0);
        let deadline = Cancellation::with_deadline(std::time::Instant::now()).unwrap();
        let attempt = OriginalSubject::new(&theory, None).narrow_small(
            &region,
            &mut scratch,
            &[],
            RegionLimits::default(),
            &deadline,
        );
        assert_eq!(attempt.result, Err(Stop::Deadline));
        assert_eq!(attempt.charged, 0);
    }
}

#[test]
fn specialized_owned_storage_is_visible_in_scratch_retention() {
    use zetesis_ferraris::{NarrowingScratch, OriginalSubject, SmallPolicy};
    let (theory, region) = small_unsatisfiable_subject();
    for policy in ["enumerate=3", "learn=3,conflicts=1000"] {
        let mut scratch = NarrowingScratch::default();
        scratch.set_small_policy(SmallPolicy::parse(policy));
        let before = scratch.retained_bytes();
        OriginalSubject::new(&theory, None)
            .narrow_small(
                &region,
                &mut scratch,
                &[],
                RegionLimits::default(),
                &Cancellation::default(),
            )
            .result
            .unwrap();
        assert!(scratch.retained_bytes() > before, "{policy}");
    }
}

#[test]
fn a_refutation_lets_the_learned_search_read_a_wider_region() {
    use zetesis_ferraris::{
        NarrowingScratch, OriginalSubject, SmallNarrowing, SmallPolicy, SmallVariant,
    };
    let (theory, refuted) = small_unsatisfiable_subject();
    let mut wider = PartialInterpretation::new(theory.atom_count());
    assert!(matches!(
        narrow_fresh(
            &theory,
            None,
            &mut wider,
            RegionLimits::default(),
            &Cancellation::default()
        )
        .unwrap()
        .0,
        Narrowing::Fixed { .. }
    ));
    let mut scratch = NarrowingScratch::default();
    // The adapted size starts at the refuted region's two open atoms.
    scratch.set_small_policy(SmallPolicy::parse("adapt=2,conflicts=1000"));
    let mut narrow = |region: &PartialInterpretation| {
        OriginalSubject::new(&theory, None)
            .narrow_small(
                region,
                &mut scratch,
                &[],
                RegionLimits::default(),
                &Cancellation::default(),
            )
            .result
            .unwrap()
    };
    assert_eq!(narrow(&wider), SmallNarrowing::Declined);
    assert_eq!(
        narrow(&refuted),
        SmallNarrowing::Refuted(SmallVariant::Learned)
    );
    assert_eq!(narrow(&wider), SmallNarrowing::Open(SmallVariant::Learned));
}

/// A caller's account granting one read at a time; from the grant after its
/// first `quiet` on, a parallel peer is idle.
struct PeerIdleAfter {
    quiet: u64,
    granted: u64,
    idle: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl PeerIdleAfter {
    fn new(quiet: u64) -> Self {
        Self {
            quiet,
            granted: 0,
            idle: std::sync::Arc::default(),
        }
    }
}

impl zetesis_algebra::Quota for PeerIdleAfter {
    type Error = Stop;

    fn reserve(&mut self, _wanted: u64) -> Result<u64, Stop> {
        self.granted += 1;
        if self.granted > self.quiet {
            self.idle.store(1, std::sync::atomic::Ordering::Relaxed);
        }
        Ok(1)
    }

    fn refund(&mut self, _unspent: u64) {}
}

/// The statistics of one narrowing of `region` by a fresh walker under
/// `policy` that yields to the peer `account` makes idle.
fn narrowed_yielding(
    theory: &Theory,
    region: &PartialInterpretation,
    policy: zetesis_ferraris::SmallPolicy,
    account: &mut PeerIdleAfter,
) -> zetesis_ferraris::SmallStatistics {
    let mut scratch = zetesis_ferraris::NarrowingScratch::default();
    scratch.set_small_policy(policy);
    scratch.yield_small_search_to(std::sync::Arc::clone(&account.idle));
    let attempt = zetesis_ferraris::OriginalSubject::new(theory, None).narrow_small_reserved(
        region,
        &mut scratch,
        &[],
        &Cancellation::default(),
        &mut zetesis_algebra::Meter::reserved(account),
    );
    assert!(attempt.result.is_ok());
    scratch.small_statistics()
}

/// The statistics of a steered learned search of the small unsatisfiable
/// subject, allowed `conflicts`, during which a parallel peer goes idle
/// right after the search is admitted.
fn searched_as_a_peer_goes_idle(conflicts: u64) -> zetesis_ferraris::SmallStatistics {
    let (theory, region) = small_unsatisfiable_subject();
    let policy = zetesis_ferraris::SmallPolicy::parse(&format!(
        "learn=3,conflicts={conflicts},steer=1,idle=1"
    ));
    // A walker that finds the peer idle from its first read yields at
    // admission, so its grants are exactly the reads before admission.
    let mut early = PeerIdleAfter::new(0);
    let declined = narrowed_yielding(&theory, &region, policy, &mut early);
    assert_eq!((declined.learned, declined.yielded), (0, 1));
    let mut late = PeerIdleAfter::new(early.granted);
    let statistics = narrowed_yielding(&theory, &region, policy, &mut late);
    assert_eq!(statistics.learned, 1, "the search was admitted");
    statistics
}

#[test]
fn a_yielding_learned_search_is_not_followed_by_a_root_probe() {
    assert_eq!(searched_as_a_peer_goes_idle(1000).root_probes, 0);
}

#[test]
fn a_yielding_learned_search_counts_as_yielded_not_spent() {
    let statistics = searched_as_a_peer_goes_idle(1000);
    assert_eq!((statistics.yielded, statistics.learned_exhausted), (1, 0));
}

#[test]
fn a_search_spent_as_a_peer_goes_idle_is_not_followed_by_a_root_probe() {
    // The search's one allowed conflict also finds the peer idle.
    assert_eq!(searched_as_a_peer_goes_idle(1).root_probes, 0);
}

#[test]
fn a_learned_search_runs_on_while_no_peer_is_idle() {
    let (theory, region) = small_unsatisfiable_subject();
    let policy = zetesis_ferraris::SmallPolicy::parse("learn=3,conflicts=1000,idle=1");
    let mut busy = PeerIdleAfter::new(u64::MAX);
    let statistics = narrowed_yielding(&theory, &region, policy, &mut busy);
    assert_eq!(statistics.learned_refuted, 1);
}
