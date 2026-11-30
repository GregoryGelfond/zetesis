//! Complete selective rounds retain exact carriers while avoiding producer work.

use crate::formula_support::GroundingWork as WorkContext;
use crate::test_support::prepared;
use std::cell::Cell;
use std::fmt::Write;

use super::{atom, location, plan, prepare};
use crate::formula::Preparation;
use crate::formula_ir::HeadIr;
use crate::formula_support::producers::testing::with_every_round_traversed;
use crate::formula_support::producers::{ProducerPlan, Producers};
use crate::formula_support::{Counters, complete};
use crate::grounding_observer::Profile;
use crate::{
    FormulaFailure, FormulaLimits, FormulaResource, GroundingObserver, GroundingOutcome,
    GroundingPhase, GroundingWork,
};
use zetesis_core::{Atom, AtomCatalog, Sign};

#[derive(Default)]
struct Observer {
    work: Cell<GroundingWork>,
    support: Cell<GroundingWork>,
}

impl GroundingObserver for Observer {
    fn enter(&self) {}
    fn exit(&self) {}
    fn details_enabled(&self) -> bool {
        true
    }
    fn phase_exit(
        &self,
        phase: GroundingPhase,
        _: Option<crate::ProgramSite>,
        _: GroundingOutcome,
        work: GroundingWork,
    ) {
        self.work.set(work);
        if phase == GroundingPhase::SupportCompletion {
            self.support.set(self.support.get().checked_sum(work));
        }
    }
}

struct Measured {
    atoms: Vec<Atom>,
    work: u64,
    operations: GroundingWork,
}

fn measure(
    source: &str,
    scheduled: bool,
    limits: &FormulaLimits,
) -> Result<Measured, FormulaFailure> {
    let Preparation {
        catalog,
        accounting,
        program: prepared,
        mut budget,
        ..
    } = prepare(source);
    let observer = Observer::default();
    let profile = Profile::new(Some(&observer));
    let mut counters = Counters::resume(accounting, profile.work());
    let catalog = profile.phase(GroundingPhase::SupportCompletion, None, || {
        let producers = if scheduled {
            Producers::prepare(
                &prepared,
                &catalog,
                limits,
                &mut counters,
                location(&prepared),
            )?
        } else {
            Producers::registered(
                &prepared,
                &catalog,
                limits,
                &mut counters,
                location(&prepared),
            )?
        };
        complete(
            catalog,
            &prepared,
            producers,
            None,
            &mut budget,
            WorkContext::new(limits, &mut counters, location(&prepared)),
        )
    })?;
    let work = counters.accounting.work;
    // Readback is outside the measured completion. It borrows its published
    // catalog under fresh limits and contributes no schedule events.
    let snapshot = catalog.snapshot(
        &FormulaLimits::default(),
        &mut Counters::default(),
        location(&prepared),
    )?;
    let mut atoms = Vec::new();
    for (_, source) in snapshot.relations.source_atoms() {
        // Explicit test-oracle export, outside measured execution.
        atoms.extend(
            source
                .iter()
                .map(|atom| atom.to_atom(zetesis_core::ValueLimits::default()).unwrap()),
        );
    }
    atoms.sort();
    Ok(Measured {
        atoms,
        work,
        operations: observer.work.get(),
    })
}

fn chain(steps: i32) -> String {
    let mut source = String::new();
    for start in 0..steps {
        write!(source, "edge({start},{}).", start + 1).unwrap();
    }
    source.push_str("reach(0).reach(Y):-reach(X),edge(X,Y).left(X):-right(X).right(X):-left(X).");
    source
}

#[test]
fn affected_rounds_avoid_repeated_producer_visits() {
    let steps = 64;
    // Facts enter support without producer visits, so the producers a full
    // traversal revisits every round are rules: the chain's, and eight more
    // disconnected cycles that no fact ever enables.
    let mut prepared = chain(steps);
    for cycle in 0..8 {
        write!(
            prepared,
            "l{cycle}(X):-r{cycle}(X).r{cycle}(X):-l{cycle}(X)."
        )
        .unwrap();
    }
    let reference = with_every_round_traversed(|| {
        measure(&prepared, false, &FormulaLimits::default()).unwrap()
    });
    let registered = measure(&prepared, false, &FormulaLimits::default()).unwrap();
    let scheduled = measure(&prepared, true, &FormulaLimits::default()).unwrap();
    let mut expected: Vec<_> = (0..steps)
        .map(|start| atom("edge", Sign::Positive, &[start, start + 1]))
        .chain((0..=steps).map(|value| atom("reach", Sign::Positive, &[value])))
        .collect();
    expected.sort();
    assert_eq!(scheduled.atoms, expected);
    assert_eq!(scheduled.atoms, registered.atoms);
    assert_eq!(scheduled.atoms, reference.atoms);
    // The 65 facts enter the first round without a producer visit. The
    // recursive producer runs once per new reach row, including the final row
    // without a successor. The disconnected cycles are never enabled. A
    // registration visits all 19 rules in the first round and then wakes
    // the recursive producer the same way. Full traversal instead visits
    // all 19 rules in each of the 66 rounds.
    assert_eq!(reference.operations.support_producer_visits, Some(1_254));
    assert_eq!(registered.operations.support_producer_visits, Some(84));
    assert_eq!(scheduled.operations.support_producer_visits, Some(65));
    assert_eq!(reference.operations.support_rounds, Some(66));
    assert_eq!(registered.operations.support_rounds, Some(66));
    assert_eq!(scheduled.operations.support_rounds, Some(66));
    assert_eq!(
        reference.operations.binding_snapshots,
        scheduled.operations.binding_snapshots
    );
    // This fixture compares producer visits, not production cost across routes.
    // Planned partner completeness admits the recursive algebra hook; the
    // registered full traversal uses the cursor. SupportProductionWork includes
    // each route's preparation and emission, including the hook's source-owned
    // buffers and rank/cache work. Fewer producer visits do not imply that this
    // different route has a smaller total production receipt. Exact hook charges
    // and refused prefixes are covered by algebra_join::accounting_tests.
    // These are accepted logical operations, not timings. The repaired hook
    // adds 39,835 units to this fixture's previously recorded 17,989.
    assert_eq!(scheduled.operations.support_production_work, Some(57_824));
    assert_eq!(reference.operations.support_production_work, Some(19_058));
    assert!(scheduled.operations.support_peak_bytes.unwrap() > 0);
}

#[test]
fn terminal_predicates_avoid_an_unused_final_snapshot() {
    let prepared = "p(1).p(2).:-p(9).";
    let reference = measure(prepared, false, &FormulaLimits::default()).unwrap();
    let scheduled = measure(prepared, true, &FormulaLimits::default()).unwrap();
    assert_eq!(
        scheduled.atoms,
        vec![
            atom("p", Sign::Positive, &[1]),
            atom("p", Sign::Positive, &[2])
        ]
    );
    assert_eq!(scheduled.atoms, reference.atoms);
    assert_eq!(scheduled.operations.support_rounds, Some(2));
    assert_eq!(reference.operations.support_rounds, Some(2));
    assert_eq!(scheduled.operations.support_snapshot_preparations, Some(1));
    assert_eq!(reference.operations.support_snapshot_preparations, Some(2));
    // The facts enter the first round without a producer visit, and the
    // constraint produces nothing.
    assert_eq!(scheduled.operations.support_producer_visits, Some(0));
    assert_eq!(reference.operations.support_producer_visits, Some(0));
}

#[test]
fn reverse_postings_preserve_signed_predicate_identity() {
    let owner =
        prepare("p(1).-p(2).p(3,4).a(X):-p(X).b(X):- -p(X).c(X,Y):-p(X,Y).twice(X,Y):-p(X),p(Y).");
    let prepared = &owner.program;
    let mut plan = plan(prepared, &owner.catalog);
    let limits = FormulaLimits::default();
    let mut counters = Counters::default();
    let components = owner
        .catalog
        .component_view(&limits, &mut counters, location(prepared))
        .unwrap()
        .unwrap();
    for (changed, expected) in [
        (vec![atom("p", Sign::Negative, &[2])], vec!["b"]),
        (vec![atom("p", Sign::Positive, &[3, 4])], vec!["c"]),
        (vec![atom("p", Sign::Positive, &[1])], vec!["a", "twice"]),
        (
            vec![
                atom("p", Sign::Positive, &[1]),
                atom("p", Sign::Positive, &[2]),
                atom("p", Sign::Negative, &[1]),
                atom("p", Sign::Negative, &[2]),
            ],
            vec!["a", "b", "twice"],
        ),
    ] {
        let changed = AtomCatalog::new(changed).unwrap();
        plan.advance(
            changed.atoms().iter(),
            &FormulaLimits::default(),
            &mut Counters::default(),
            location(prepared),
        )
        .unwrap();
        let mut schedule = plan.schedule();
        let mut actual = Vec::new();
        let mut previous = None;
        while let Some(index) = schedule
            .next(
                &FormulaLimits::default(),
                &mut Counters::default(),
                location(prepared),
            )
            .unwrap()
        {
            assert!(previous.is_none_or(|previous| previous < index));
            previous = Some(index);
            let HeadIr::Normal(Some(head)) = &prepared.rules_without_facts()[index].head else {
                panic!("a posting must name a producer")
            };
            actual.push(
                head.get(
                    components,
                    &limits,
                    &mut counters,
                    prepared.rules_without_facts()[index].location,
                )
                .unwrap()
                .predicate()
                .name(),
            );
        }
        actual.sort_unstable();
        assert_eq!(actual, expected);
    }
}

#[test]
fn the_plan_refuses_a_published_predicate_it_does_not_name() {
    // A plan certifies that every predicate a round can publish is one of
    // its source's: an atom of another is not its catalog's.
    let owner = prepare("p(1).a(X):-p(X).");
    let prepared = &owner.program;
    let mut plan = plan(prepared, &owner.catalog);
    let foreign = AtomCatalog::new(vec![atom("zz", Sign::Positive, &[1])]).unwrap();
    let result = plan.advance(
        foreign.atoms().iter(),
        &FormulaLimits::default(),
        &mut Counters::default(),
        location(prepared),
    );
    assert!(matches!(
        result,
        Err(FormulaFailure::SupportRelation {
            error: zetesis_core::relation::Failure::Owner,
            ..
        })
    ));
}

/// The rules the next round visits, in order.
fn visited(producers: &Producers<'_>, location: crate::ProgramSite) -> Vec<usize> {
    let mut schedule = producers.schedule();
    let mut selected = Vec::new();
    while let Some(rule) = schedule
        .next(
            &FormulaLimits::default(),
            &mut Counters::default(),
            location,
        )
        .unwrap()
    {
        selected.push(rule);
    }
    selected
}

#[test]
fn a_registration_wakes_a_certified_producer_by_the_predicates_it_reads() {
    // The choice keeps the source from a whole-program plan. Both rules are
    // visited in the first round; afterwards the rule of `a` is visited
    // only after `p` gained an atom, and the choice, which reads nothing,
    // never again. A registration does not certify the predicates a round
    // can publish, so an atom of one it does not name wakes no rule and is
    // no failure.
    let owner = prepare("p(1).{c}.a(X):-p(X).");
    let prepared = &owner.program;
    let limits = FormulaLimits::default();
    let mut counters = Counters::default();
    let site = location(prepared);
    let mut producers =
        Producers::registered(prepared, &owner.catalog, &limits, &mut counters, site).unwrap();
    assert_eq!(visited(&producers, site), [0, 1]);
    let reader = prepared
        .rules_without_facts()
        .iter()
        .position(|rule| matches!(rule.head, HeadIr::Normal(Some(_))))
        .unwrap();
    for (published, expected) in [
        (atom("zz", Sign::Positive, &[1]), vec![]),
        (atom("p", Sign::Positive, &[2]), vec![reader]),
        (atom("c", Sign::Positive, &[]), vec![]),
        (atom("p", Sign::Negative, &[2]), vec![]),
    ] {
        let delta = AtomCatalog::new(vec![published]).unwrap();
        producers
            .advance(delta.atoms().iter(), &limits, &mut counters, site)
            .unwrap();
        assert_eq!(visited(&producers, site), expected);
    }
}

fn selected_rules(plan: &ProducerPlan<'_>, location: crate::ProgramSite) -> Vec<usize> {
    let mut schedule = plan.schedule();
    let mut selected = Vec::new();
    while let Some(rule) = schedule
        .next(
            &FormulaLimits::default(),
            &mut Counters::default(),
            location,
        )
        .unwrap()
    {
        selected.push(rule);
    }
    selected
}

#[test]
fn repeated_canonical_predicates_need_only_identity_work() {
    let owner = prepare("long_predicate(1).a(X):-long_predicate(X).");
    let prepared = &owner.program;
    let mut plan = plan(prepared, &owner.catalog);
    let atoms = AtomCatalog::new(vec![
        atom("long_predicate", Sign::Positive, &[1]),
        atom("long_predicate", Sign::Positive, &[2]),
    ])
    .unwrap();
    let limits = FormulaLimits::default();
    let mut first = Counters::default();
    plan.advance(
        atoms.atoms().iter().take(1),
        &limits,
        &mut first,
        location(prepared),
    )
    .unwrap();
    let expected = selected_rules(&plan, location(prepared));
    assert_eq!(expected.len(), 1);

    // The extra row requires one iterator permit and one scoped identity
    // permit. Neither repeats the foreign graph lookup nor scans the name.
    let exact = FormulaLimits {
        max_work: first.accounting.work + 2,
        ..limits
    };
    let mut repeated = Counters::default();
    plan.advance(
        atoms.atoms().iter(),
        &exact,
        &mut repeated,
        location(prepared),
    )
    .unwrap();
    assert_eq!(repeated.accounting.work, exact.max_work);
    assert_eq!(selected_rules(&plan, location(prepared)), expected);

    // Replacing the first call's terminal iterator permit with the second
    // row's visit leaves exactly the equality permit unadmitted.
    let stopped = FormulaLimits {
        max_work: first.accounting.work,
        ..limits
    };
    let visited = Cell::new(0);
    let mut failed = Counters::default();
    let result = plan.advance(
        atoms
            .atoms()
            .iter()
            .inspect(|_| visited.set(visited.get() + 1)),
        &stopped,
        &mut failed,
        location(prepared),
    );
    assert!(matches!(result, Err(FormulaFailure::Limit {
        resource: FormulaResource::Work, observed, limit, ..
    }) if limit == u128::from(stopped.max_work) && observed == limit + 1));
    assert_eq!(visited.get(), 2);
    assert_eq!(failed.accounting.work, stopped.max_work);
}

#[test]
fn interrupted_rounds_do_not_publish_a_partial_carrier() {
    let prepared = chain(4);
    let reference = measure(&prepared, false, &FormulaLimits::default()).unwrap();
    let complete = measure(&prepared, true, &FormulaLimits::default()).unwrap();
    for maximum in [0, complete.work / 2, complete.work - 1] {
        let limits = FormulaLimits {
            max_work: maximum,
            ..FormulaLimits::default()
        };
        let Err(error) = measure(&prepared, true, &limits) else {
            panic!("an unfinished support round cannot return its catalog");
        };
        assert!(
            matches!(error, FormulaFailure::Limit { resource: FormulaResource::Work, observed, limit, .. } if observed > limit && limit == u128::from(maximum))
        );
        let retry = measure(&prepared, true, &FormulaLimits::default()).unwrap();
        assert_eq!(retry.atoms, reference.atoms);
        assert_eq!(retry.operations, complete.operations);
    }
}

#[test]
fn wake_capacity_shares_the_support_allowance() {
    let prepared = chain(3);
    let complete = measure(&prepared, true, &FormulaLimits::default()).unwrap();
    let peak = usize::try_from(complete.operations.support_peak_bytes.unwrap()).unwrap();
    assert!(peak > 0);
    let inclusive = measure(
        &prepared,
        true,
        &FormulaLimits {
            max_support_bytes: peak,
            ..FormulaLimits::default()
        },
    )
    .unwrap();
    assert_eq!(inclusive.atoms, complete.atoms);
    assert_eq!(inclusive.operations, complete.operations);
    // The final empty join still creates the three-column source copy in
    // bindings_to_atoms. Its outer vector grows from capacity two to the
    // preferred four. The existing source reserve policy uses exact capacity
    // three when the preferred replacement overlap does not fit. That removes
    // one spare Vec header from this fixture's peak; no payload row is removed.
    let minimum = peak - size_of::<Vec<i32>>();
    let mut exact_operations = complete.operations;
    exact_operations.support_peak_bytes = Some(u64::try_from(minimum).unwrap());
    for maximum in [peak - 1, minimum] {
        let compact = measure(
            &prepared,
            true,
            &FormulaLimits {
                max_support_bytes: maximum,
                ..FormulaLimits::default()
            },
        )
        .unwrap();
        assert_eq!(compact.atoms, complete.atoms);
        assert_eq!(compact.work, complete.work);
        assert_eq!(compact.operations, exact_operations);
    }
    let Err(error) = measure(
        &prepared,
        true,
        &FormulaLimits {
            max_support_bytes: minimum - 1,
            ..FormulaLimits::default()
        },
    ) else {
        panic!("the exact three-column replacement overlap must fit");
    };
    assert!(matches!(
        error,
        FormulaFailure::Limit {
            resource: FormulaResource::SupportBytes,
            limit,
            observed,
            ..
        } if limit == (minimum - 1) as u128 && observed == minimum as u128
    ));
}

#[test]
fn empty_wake_sets_do_not_discharge_original_constraints() {
    for (source, expected) in [
        ("p(1).:-p(1).", [false, false]),
        ("p(1).:-p(2).", [false, true]),
    ] {
        let observer = Observer::default();
        let admitted = prepared(source)
            .ground_with_observer(Some(&observer))
            .unwrap();
        let expected_atom = atom("p", Sign::Positive, &[1]);
        assert_eq!(
            admitted.atoms().iter().collect::<Vec<_>>(),
            [zetesis_core::catalog::AtomRef::from(&expected_atom)]
        );
        assert_eq!(observer.support.get().support_rounds, Some(2));
        assert_eq!(
            observer.support.get().support_snapshot_preparations,
            Some(1)
        );
        for (mask, expected) in expected.into_iter().enumerate() {
            let interpretation =
                zetesis_ferraris::Interpretation::new(admitted.theory(), (mask == 1).then_some(0))
                    .unwrap();
            assert_eq!(
                zetesis_ferraris::models(
                    admitted.theory(),
                    &interpretation,
                    zetesis_ferraris::Limits::default(),
                    &zetesis_algebra::Cancellation::default()
                )
                .unwrap(),
                expected
            );
        }
    }
}

#[test]
fn affected_schedule_resumes_each_stopped_word_prefix() {
    use crate::formula_support::producers::wake::Schedule;
    use crate::test_support::given_site;
    use zetesis_algebra::words::Words;

    // Four lane reads and four selections. The empty third lane still costs
    // its read; a refused selection must leave that same rule pending.
    let words = [1_u64 << 63, 3, 0, 2];
    for maximum in 0..=8 {
        let mut schedule = Schedule::Affected {
            words: Words::new(&words[..]),
            next: 0,
            remaining: Words::<u64>::bits(0),
        };
        let mut counters = Counters::default();
        let limits = FormulaLimits {
            max_work: maximum,
            ..FormulaLimits::default()
        };
        let mut selected = Vec::new();
        loop {
            match schedule.next(&limits, &mut counters, given_site()) {
                Ok(Some(rule)) => selected.push(rule),
                Ok(None) => {
                    assert_eq!(maximum, 8);
                    break;
                }
                Err(error) => {
                    assert!(maximum < 8);
                    assert!(matches!(error, FormulaFailure::Limit {
                        resource: FormulaResource::Work, observed, limit, ..
                    } if limit == u128::from(maximum) && observed == limit + 1));
                    break;
                }
            }
        }
        assert_eq!(counters.accounting.work, maximum);
        while let Some(rule) = schedule
            .next(&FormulaLimits::default(), &mut counters, given_site())
            .unwrap()
        {
            selected.push(rule);
        }
        assert_eq!(selected, [63, 64, 65, 193]);
        assert_eq!(counters.accounting.work, 8);
    }
}
