//! A completed negative scan covers unchanged witnesses; disjoint occurrence
//! anchors supply every new witness without changing the conservative unit test.

mod cuts;
mod polarities;

use super::*;
use crate::GroundingPhase;
use crate::formula_support::{Accounting, testing::budget};
use crate::grounding_observer::Profile;
use crate::test_support::Observer;
use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    refuted: bool,
    units: BTreeSet<(usize, bool)>,
}

fn scan(
    owner: &HybridFormula,
    region: &PartialInterpretation,
    delta: Option<&[usize]>,
) -> (Outcome, u64) {
    let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
    let prepared = checker.prepared.as_mut().unwrap();
    let observer = Observer::default();
    let profile = Profile::new(Some(&observer));
    let mut counters = Counters::resume(Accounting::default(), profile.work());
    prepared
        .prepare_selection(owner.core(), &mut counters)
        .unwrap();
    assert!(eligible(prepared, &mut budget(), &mut counters).unwrap());
    prepared.incremental_eligible = Some(true);
    assert_eq!(prepared.source.rules.len(), 1);
    let mut outcome = Outcome {
        refuted: false,
        units: BTreeSet::new(),
    };
    profile
        .phase(GroundingPhase::RuleInstantiation, None, || {
            let result = scan_selected_rule(
                prepared,
                &mut budget(),
                &mut counters,
                region,
                0,
                delta,
                |value, _| {
                    let (atom, held) = match value {
                        ConstraintConsequence::Hold { atom, .. } => (atom, true),
                        ConstraintConsequence::Cut { atom, .. } => (atom, false),
                        ConstraintConsequence::Refuted { .. } => return Ok(true),
                        ConstraintConsequence::NoConsequence => unreachable!(),
                    };
                    outcome.refuted |= outcome.units.contains(&(atom, !held));
                    outcome.units.insert((atom, held));
                    Ok(outcome.refuted)
                },
            )
            .unwrap();
            outcome.refuted |= matches!(result, ConstraintConsequence::Refuted { .. });
            Ok::<_, FormulaFailure>(())
        })
        .unwrap();
    if outcome.refuted {
        outcome.units.clear();
    }
    (outcome, observer.0.get().join_rows.unwrap_or(0))
}

fn synchronized(checker: &mut crate::ConstraintChecker<'_>, region: &PartialInterpretation) {
    let prepared = checker.prepared.as_mut().unwrap();
    let mut counters = Counters::default();
    let mut incremental = prepared.incremental.take().unwrap();
    incremental
        .synchronize(prepared, region, &mut counters)
        .unwrap();
    prepared.incremental = Some(incremental);
}

/// A checker of `owner` after a clean first pass over the all-open region.
fn completed(owner: &HybridFormula) -> crate::ConstraintChecker<'_> {
    let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
    let region = PartialInterpretation::new(owner.atom_catalog().atoms().len());
    assert_eq!(
        pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::NoConsequence
    );
    assert_eq!(state(&checker).scans, [Scan::Clean]);
    checker
}

#[test]
fn bounded_unions_match_complete_region_scans() {
    let mut multi_changes = 0;
    for source in [
        include_str!(
            "../../../../../tests/fixtures/streamed-consequences/two-positive-negative.lp"
        ),
        include_str!(
            "../../../../../tests/fixtures/streamed-consequences/two-positive-double-negative.lp"
        ),
        include_str!(
            "../../../../../tests/fixtures/streamed-consequences/same-predicate-distinct.lp"
        ),
        include_str!("../../../../../tests/fixtures/streamed-consequences/same-predicate-alias.lp"),
        include_str!("../../../../../tests/fixtures/streamed-consequences/nested-positive-join.lp"),
        include_str!("../../../../../tests/fixtures/streamed-consequences/delta/alias-unit.lp"),
        include_str!(
            "../../../../../tests/fixtures/streamed-consequences/delta/repeated-pivots.lp"
        ),
    ] {
        let owner = hybrid(source);
        let atoms = owner.atom_catalog().atoms().len();
        assert!(atoms <= 4);
        let mut eligible_changes = 0;
        for encoding in 0..3_usize.pow(u32::try_from(atoms).unwrap()) {
            let mut old = PartialInterpretation::new(atoms);
            let mut digits = encoding;
            for atom in 0..atoms {
                match digits % 3 {
                    1 => {
                        assert!(old.assign(atom, true));
                    }
                    2 => {
                        assert!(old.assign(atom, false));
                    }
                    _ => {}
                }
                digits /= 3;
            }
            let (prior, _) = scan(&owner, &old, None);
            if prior.refuted || !prior.units.is_empty() {
                continue;
            }
            for subset in 1..(1_usize << atoms) {
                let mut next = old.clone();
                let mut valid = true;
                for changed in 0..atoms {
                    if subset & (1 << changed) != 0 {
                        valid &= old.value(changed).is_none();
                        if valid {
                            assert!(next.assign(changed, true));
                        }
                    }
                }
                if !valid {
                    continue;
                }
                let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
                assert_eq!(
                    pass(&mut checker, &old, ConstraintRegionPass::First),
                    ConstraintConsequence::NoConsequence
                );
                synchronized(&mut checker, &next);
                let Scan::PositiveDelta(changed) = state(&checker).scans[0] else {
                    continue;
                };
                eligible_changes += 1;
                multi_changes += usize::from(changed.as_slice().len() > 1);
                let (full, _) = scan(&owner, &next, None);
                let (anchored, _) = scan(&owner, &next, Some(changed.as_slice()));
                let (overlapping, _) =
                    crate::formula_hybrid::consequences::partition_tests::overlapping(|| {
                        scan(&owner, &next, Some(changed.as_slice()))
                    });
                assert_eq!(
                    anchored, overlapping,
                    "disjoint and overlapping anchors: {source}, {changed:?}"
                );
                assert_eq!(
                    anchored, full,
                    "{source}: region {encoding}, changes {changed:?}"
                );
            }
        }
        assert!(
            eligible_changes > 0,
            "fixture must exercise the delta route: {source}"
        );
    }
    assert!(multi_changes > 0, "the multi-atom route must be exercised");
}

#[test]
fn an_anchor_reduces_actual_source_visits() {
    let owner = hybrid(include_str!(
        "../../../../../tests/fixtures/streamed-consequences/delta/late-anchor.lp"
    ));
    let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
    let mut region = PartialInterpretation::new(owner.atom_catalog().atoms().len());
    assert_eq!(
        pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::NoConsequence
    );
    let changed = owner
        .atom_catalog()
        .atoms()
        .iter()
        .position(|atom| {
            atom.predicate().name() == "p"
                && atom.values().get(0).unwrap().descriptor()
                    == zetesis_core::ValueNodeRef::Number(16)
        })
        .unwrap();
    assert!(region.assign(changed, true));
    synchronized(&mut checker, &region);
    assert_eq!(
        state(&checker).scans,
        [Scan::PositiveDelta(ChangedAtoms::one(changed))]
    );
    let (full, full_rows) = scan(&owner, &region, None);
    let (anchored, anchor_rows) = scan(&owner, &region, Some(&[changed]));
    assert_eq!(anchored, full);
    assert_eq!(anchored.units, BTreeSet::from([(atom(&owner, "q"), false)]));
    assert!(anchor_rows < full_rows, "{anchor_rows} versus {full_rows}");
}

#[test]
fn several_anchors_reduce_actual_source_visits() {
    let owner = hybrid(include_str!(
        "../../../../../tests/fixtures/streamed-consequences/delta/late-anchor.lp"
    ));
    let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
    let mut region = PartialInterpretation::new(owner.atom_catalog().atoms().len());
    assert_eq!(
        pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::NoConsequence
    );
    for (position, atom) in owner.atom_catalog().atoms().iter().enumerate() {
        if atom.predicate().name() == "p"
            && matches!(
                atom.values().get(0).unwrap().descriptor(),
                zetesis_core::ValueNodeRef::Number(15 | 16)
            )
        {
            assert!(region.assign(position, true));
        }
    }
    synchronized(&mut checker, &region);
    let Scan::PositiveDelta(changed) = state(&checker).scans[0] else {
        panic!("both held atoms must anchor the scan")
    };
    assert_eq!(changed.as_slice().len(), 2);
    let (full, full_rows) = scan(&owner, &region, None);
    let (anchored, anchor_rows) = scan(&owner, &region, Some(changed.as_slice()));
    assert_eq!(anchored, full);
    assert_eq!(anchored.units, BTreeSet::from([(atom(&owner, "q"), false)]));
    assert!(anchor_rows < full_rows, "{anchor_rows} versus {full_rows}");
}

#[test]
fn deferred_deltas_survive_draining_other_units() {
    let owner = hybrid(include_str!(
        "../../../../../tests/fixtures/streamed-consequences/delta/deferred.lp"
    ));
    let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
    let mut region = PartialInterpretation::new(owner.atom_catalog().atoms().len());
    assert_eq!(
        pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::NoConsequence
    );
    let r = atom(&owner, "r");
    assert!(region.assign(atom(&owner, "q"), true));
    assert!(region.assign(r, true));
    let first = pass(&mut checker, &region, ConstraintRegionPass::First);
    assert_eq!(
        state(&checker).scans[1],
        Scan::PositiveDelta(ChangedAtoms::one(r))
    );
    let second = pass(&mut checker, &region, ConstraintRegionPass::Continue);
    assert_eq!(
        state(&checker).scans[1],
        Scan::PositiveDelta(ChangedAtoms::one(r))
    );
    for unit in [first, second] {
        let ConstraintConsequence::Cut { atom, .. } = unit else {
            panic!("expected queued cut")
        };
        assert!(region.assign(atom, false));
    }
    assert!(
        matches!(pass(&mut checker, &region, ConstraintRegionPass::Continue),
        ConstraintConsequence::Cut { atom: cut, .. } if cut == atom(&owner, "s"))
    );
    assert_eq!(
        state(&checker).scans[1],
        Scan::Full,
        "productive scans cannot retain a negative premise"
    );
}

#[test]
fn deferred_distinct_changes_accumulate_anchors() {
    let owner = hybrid(include_str!(
        "../../../../../tests/fixtures/streamed-consequences/delta/deferred.lp"
    ));
    let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
    let mut region = PartialInterpretation::new(owner.atom_catalog().atoms().len());
    assert_eq!(
        pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::NoConsequence
    );
    let r = atom(&owner, "r");
    assert!(region.assign(atom(&owner, "q"), true));
    assert!(region.assign(r, true));
    let first = pass(&mut checker, &region, ConstraintRegionPass::First);
    assert_eq!(
        state(&checker).scans[1],
        Scan::PositiveDelta(ChangedAtoms::one(r))
    );
    // The next pass drains an earlier rule's pending unit, but it must first
    // accumulate this second relevant change into the deferred rule's state.
    assert!(region.assign(atom(&owner, "s"), true));
    let second = pass(&mut checker, &region, ConstraintRegionPass::Continue);
    let Scan::PositiveDelta(changed) = state(&checker).scans[1] else {
        panic!("both deferred changes must be retained")
    };
    assert_eq!(changed.as_slice(), &[r, atom(&owner, "s")]);
    for unit in [first, second] {
        let ConstraintConsequence::Cut { atom, .. } = unit else {
            panic!("expected queued cut")
        };
        assert!(region.assign(atom, false));
    }
    assert!(matches!(
        pass(&mut checker, &region, ConstraintRegionPass::Continue),
        ConstraintConsequence::Refuted { .. }
    ));
}

#[test]
fn enabling_nonpositive_occurrences_decline_anchors() {
    for (source, held) in [
        (
            include_str!(
                "../../../../../tests/fixtures/streamed-consequences/delta/positive-negative-alias.lp"
            ),
            false,
        ),
        (
            include_str!(
                "../../../../../tests/fixtures/streamed-consequences/delta/positive-double-alias.lp"
            ),
            true,
        ),
    ] {
        let owner = hybrid(source);
        let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
        let mut region = PartialInterpretation::new(owner.atom_catalog().atoms().len());
        assert_eq!(
            pass(&mut checker, &region, ConstraintRegionPass::First),
            ConstraintConsequence::NoConsequence
        );
        assert!(if held {
            region.assign(atom(&owner, "p"), true)
        } else {
            region.assign(atom(&owner, "p"), false)
        });
        synchronized(&mut checker, &region);
        assert_eq!(state(&checker).scans, [Scan::Full]);
    }
}

#[test]
fn generated_rules_decline_anchors() {
    let owner = hybrid(include_str!(
        "../../../../../tests/fixtures/streamed-consequences/generated-negative.lp"
    ));
    let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
    let mut region = PartialInterpretation::new(owner.atom_catalog().atoms().len());
    assert_eq!(
        pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::NoConsequence
    );
    assert!(
        checker.prepared.as_ref().unwrap().source.rules[0]
            .body
            .iter()
            .any(|literal| crate::formula_binding_cursor::target(literal).is_some())
    );
    let p = owner
        .atom_catalog()
        .atoms()
        .iter()
        .position(|atom| atom.predicate().name() == "p")
        .unwrap();
    assert!(region.assign(p, true));
    synchronized(&mut checker, &region);
    assert_eq!(state(&checker).scans, [Scan::Full]);
    assert_eq!(
        scan(&owner, &region, Some(&[p])).0,
        scan(&owner, &region, None).0
    );
}

#[test]
fn repeated_occurrences_retain_one_delta() {
    let owner = hybrid(include_str!(
        "../../../../../tests/fixtures/streamed-consequences/delta/alias-unit.lp"
    ));
    let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
    let mut region = PartialInterpretation::new(owner.atom_catalog().atoms().len());
    assert_eq!(
        pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::NoConsequence
    );
    let p = owner
        .atom_catalog()
        .atoms()
        .iter()
        .position(|atom| atom.predicate().name() == "p")
        .unwrap();
    assert!(region.assign(p, true));
    synchronized(&mut checker, &region);
    assert_eq!(
        state(&checker).scans,
        [Scan::PositiveDelta(ChangedAtoms::one(p))]
    );
    synchronized(&mut checker, &region);
    assert_eq!(
        state(&checker).scans,
        [Scan::PositiveDelta(ChangedAtoms::one(p))]
    );
    assert!(
        matches!(pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::Cut { atom: cut, .. } if cut == atom(&owner, "q"))
    );
    assert_eq!(
        state(&checker).pending.len(),
        1,
        "overlapping anchors coalesce the same unit"
    );
}

#[test]
fn several_positive_atoms_retain_all_anchors() {
    let owner = hybrid(include_str!(
        "../../../../../tests/fixtures/streamed-consequences/delta/repeated-pivots.lp"
    ));
    let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
    let mut region = PartialInterpretation::new(owner.atom_catalog().atoms().len());
    assert_eq!(
        pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::NoConsequence
    );
    for (position, atom) in owner.atom_catalog().atoms().iter().enumerate() {
        if atom.predicate().name() == "p" {
            assert!(region.assign(position, true));
        }
    }
    synchronized(&mut checker, &region);
    let Scan::PositiveDelta(changed) = state(&checker).scans[0] else {
        panic!("both positive atoms must remain eligible")
    };
    assert_eq!(changed.as_slice().len(), 2);
    assert!(
        changed
            .as_slice()
            .iter()
            .all(|&atom| region.value(atom) == Some(true))
    );
    assert_eq!(
        scan(&owner, &region, Some(changed.as_slice())).0,
        scan(&owner, &region, None).0
    );
    let unit = pass(&mut checker, &region, ConstraintRegionPass::First);
    assert!(
        matches!(unit, ConstraintConsequence::Cut { atom: cut, .. } if cut == atom(&owner, "q"))
    );
    assert_eq!(
        state(&checker).pending.len(),
        1,
        "all overlapping anchors coalesce the same unit"
    );
}

#[test]
fn overflowing_predicate_changes_keep_the_complete_scan() {
    let owner = hybrid(include_str!(
        "../../../../../tests/fixtures/streamed-consequences/delta/late-anchor.lp"
    ));
    let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
    let mut region = PartialInterpretation::new(owner.atom_catalog().atoms().len());
    assert_eq!(
        pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::NoConsequence
    );
    let changes: Vec<_> = owner
        .atom_catalog()
        .atoms()
        .iter()
        .enumerate()
        .filter(|(_, atom)| atom.predicate().name() == "p")
        .take(DELTA_ATOMS + 1)
        .map(|(position, _)| position)
        .collect();
    assert_eq!(changes.len(), DELTA_ATOMS + 1);
    for atom in changes {
        assert!(region.assign(atom, true));
    }
    synchronized(&mut checker, &region);
    assert_eq!(state(&checker).scans, [Scan::Full]);
    assert!(
        matches!(pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::Cut { atom: cut, .. } if cut == atom(&owner, "q"))
    );
}

#[test]
fn overflowing_deferred_changes_keep_the_complete_scan() {
    let owner = hybrid(include_str!(
        "../../../../../tests/fixtures/streamed-consequences/delta/late-anchor.lp"
    ));
    let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
    let mut region = PartialInterpretation::new(owner.atom_catalog().atoms().len());
    assert_eq!(
        pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::NoConsequence
    );
    let changes: Vec<_> = owner
        .atom_catalog()
        .atoms()
        .iter()
        .enumerate()
        .filter(|(_, atom)| atom.predicate().name() == "p")
        .take(DELTA_ATOMS + 1)
        .map(|(position, _)| position)
        .collect();
    assert_eq!(changes.len(), DELTA_ATOMS + 1);
    for (index, &atom) in changes.iter().enumerate() {
        assert!(region.assign(atom, true));
        // Each pass sees one predicate change, but a deferred rule owes the
        // union since its last completed negative scan, not only the last pass.
        synchronized(&mut checker, &region);
        if index < DELTA_ATOMS {
            let Scan::PositiveDelta(pending) = state(&checker).scans[0] else {
                panic!("bounded prefix remains eligible")
            };
            assert_eq!(pending.as_slice(), &changes[..=index]);
        }
    }
    assert_eq!(state(&checker).scans, [Scan::Full]);
}

#[test]
fn mixed_positive_and_negative_changes_keep_the_complete_scan() {
    let owner = hybrid(include_str!(
        "../../../../../tests/fixtures/streamed-consequences/two-positive-negative.lp"
    ));
    let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
    let mut region = PartialInterpretation::new(owner.atom_catalog().atoms().len());
    assert_eq!(
        pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::NoConsequence
    );
    assert!(region.assign(atom(&owner, "p"), true));
    assert!(region.assign(atom(&owner, "r"), false));
    synchronized(&mut checker, &region);
    assert_eq!(state(&checker).scans, [Scan::Full]);
    assert!(
        matches!(pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::Cut { atom: cut, .. } if cut == atom(&owner, "q"))
    );
}

#[test]
fn interrupted_anchor_unions_retire_their_premise() {
    let owner = hybrid(include_str!(
        "../../../../../tests/fixtures/streamed-consequences/delta/late-anchor.lp"
    ));
    let old = PartialInterpretation::new(owner.atom_catalog().atoms().len());
    let mut next = old.clone();
    for (position, atom) in owner.atom_catalog().atoms().iter().enumerate() {
        if atom.predicate().name() == "p"
            && matches!(
                atom.values().get(0).unwrap().descriptor(),
                zetesis_core::ValueNodeRef::Number(15 | 16)
            )
        {
            assert!(next.assign(position, true));
        }
    }
    let warmed = || {
        let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
        assert_eq!(
            pass(&mut checker, &old, ConstraintRegionPass::First),
            ConstraintConsequence::NoConsequence
        );
        checker
    };
    let mut baseline = warmed();
    synchronized(&mut baseline, &next);
    assert!(
        matches!(state(&baseline).scans[0], Scan::PositiveDelta(atoms) if atoms.as_slice().len() == 2)
    );
    let mut baseline = warmed();
    let before = baseline.statistics().work;
    let expected = pass(&mut baseline, &next, ConstraintRegionPass::First);
    let work = baseline.statistics().work - before;
    assert!(work > 0);
    for limit in 0..work {
        let mut checker = warmed();
        checker.limits.max_work = limit;
        let before = checker.statistics().work;
        let error = checker
            .consequence_region(
                owner.core_theory(),
                &next,
                &Cancellation::default(),
                ConstraintRegionPass::First,
            )
            .unwrap_err();
        assert!(matches!(
            error.cause,
            crate::ConstraintCheckCause::Source(_)
        ));
        assert!(error.statistics.work - before <= limit);
        assert!(!state(&checker).valid);
        checker.limits.max_work = ConstraintCheckLimits::default().max_work;
        checker.settle_check();
        assert_eq!(
            pass(&mut checker, &next, ConstraintRegionPass::First),
            expected
        );
    }
}

#[test]
fn an_anchor_keeps_structural_pattern_matching() {
    let owner = hybrid(include_str!(
        "../../../../../tests/fixtures/streamed-consequences/delta/structural-anchor.lp"
    ));
    let mut checker = owner.checker(ConstraintCheckLimits::default()).unwrap();
    let mut region = PartialInterpretation::new(owner.atom_catalog().atoms().len());
    assert_eq!(
        pass(&mut checker, &region, ConstraintRegionPass::First),
        ConstraintConsequence::NoConsequence
    );
    let other = owner
        .atom_catalog()
        .atoms()
        .iter()
        .position(|atom| {
            atom.predicate().name() == "p"
                && matches!(
                    atom.values().get(0).unwrap().descriptor(),
                    zetesis_core::ValueNodeRef::Function { name: "g", .. }
                )
        })
        .unwrap();
    assert!(region.assign(other, true));
    synchronized(&mut checker, &region);
    assert_eq!(
        state(&checker).scans,
        [Scan::Clean],
        "the conservative classifier excludes g"
    );
    // Exercise the underlying anchor independently: bypassing a necessary
    // prepared posting must not turn p(g(1)) into a p(f(X)) match.
    let (anchored, _) = scan(&owner, &region, Some(&[other]));
    assert_eq!(
        anchored,
        Outcome {
            refuted: false,
            units: BTreeSet::new()
        }
    );
}
