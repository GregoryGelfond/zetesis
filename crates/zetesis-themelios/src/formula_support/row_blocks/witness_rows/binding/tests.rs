use std::num::NonZeroUsize;

use super::*;
use crate::formula_support::row_blocks::witness_rows::Replay;
use crate::formula_support::row_blocks::{coordinator, cursor_rows::CursorRows};
use crate::formula_support::{Ir, Join, SourceExecution, testing, with_source_workers};
use crate::{FormulaLimits, FormulaResource};
use zetesis_core::{Value, ValueLimits};

fn values(
    binding: &Binding<'_>,
    computation: &Computation<'_, '_>,
    location: crate::ProgramSite,
) -> Vec<Value> {
    // A rejection before a later bind leaves that variable unset. The charge
    // is the observation; the missing term is not part of the row.
    (0..binding.len())
        .filter(|&slot| binding.is_bound(slot, location).unwrap())
        .map(|slot| {
            computation
                .read()
                .term(&binding.key(slot, location).unwrap())
                .unwrap()
                .to_value(ValueLimits::default())
                .unwrap()
        })
        .collect()
}

fn compare(source: &str, workers: usize, inspect_first: bool) -> usize {
    let mut submitted = 0;
    testing::with_completed_source(source, |program, support, computation, counters| {
        let rule = program.rules_without_facts().last().unwrap();
        let location = rule.location;
        let limits = FormulaLimits::default();
        let mut budget = testing::budget();
        let mut cursor = Join::rule(
            Ir::Source(rule),
            support,
            computation,
            &limits,
            &mut budget,
            counters,
        )
        .unwrap();
        let (actual, tasks) = with_source_workers(NonZeroUsize::new(workers).unwrap(), || {
            let execution = SourceExecution::new();
            let rows =
                CursorRows::prepare_producer(rule, &mut cursor, computation, &limits, counters)
                    .unwrap()
                    .unwrap();
            let plan = WitnessPlan::for_emission(
                rows.descriptor(),
                support,
                computation,
                &limits,
                counters,
            )
            .unwrap();
            let mut completed = coordinator::stage_witnesses(
                execution.executor().unwrap(),
                &plan,
                &mut budget,
                Context::new(&*computation, &limits, counters, location),
            )
            .unwrap();
            completed
                .attach_reservation(Context::new(&*computation, &limits, counters, location))
                .unwrap();
            let mut replay = Replay::new(
                &plan,
                support,
                Context::new(&*computation, &limits, counters, location),
            )
            .unwrap();
            let mut binding = None;
            let mut actual = Vec::new();
            for batch in completed.results() {
                let mut selected = replay.batch(batch, &limits, counters).unwrap();
                while let Some(row) = selected
                    .next(Context::new(&*computation, &limits, counters, location))
                    .unwrap()
                {
                    if binding.is_none() {
                        binding = Some(initial_binding(
                            &plan,
                            &row,
                            rows.descriptor(),
                            support,
                            Context::new(&*computation, &limits, counters, location),
                            inspect_first,
                        ));
                    }
                    let binding = binding
                        .as_mut()
                        .unwrap()
                        .read(
                            &row,
                            Context::new(&*computation, &limits, counters, location),
                        )
                        .unwrap();
                    actual.push(values(binding, computation, location));
                }
            }
            actual
        });
        let mut expected = Vec::new();
        while let Some(binding) = cursor
            .next(computation, &limits, &mut budget, counters, location)
            .unwrap()
        {
            expected.push(values(&binding, computation, location));
        }
        assert!(
            !cursor.take_family().finish(),
            "the complete flat-positive family is defined"
        );
        assert_eq!(
            actual, expected,
            "all bindings retain exact serial order and typed values"
        );
        submitted = tasks;
    });
    submitted
}

fn initial_binding<'plan, 'source: 'plan>(
    plan: &'plan WitnessPlan<'plan, 'source>,
    row: &WitnessRow<'_, 'source>,
    descriptor: super::super::super::cursor_rows::Descriptor<'plan, 'source>,
    support: &crate::formula_support::Support<'source>,
    context: Context<'_, &Computation<'_, '_>>,
    inspect_first: bool,
) -> RowBinding<'plan, 'source> {
    let Context {
        computation,
        work:
            GroundingWork {
                limits,
                counters,
                location,
            },
    } = context;
    if inspect_first {
        inspect(
            plan,
            row,
            descriptor,
            support,
            computation,
            limits,
            counters,
        );
    }
    RowBinding::new(
        plan,
        row,
        Context::new(computation, limits, counters, location),
    )
    .unwrap()
}

fn inspect<'plan, 'source: 'plan>(
    plan: &'plan WitnessPlan<'plan, 'source>,
    row: &WitnessRow<'_, 'source>,
    descriptor: super::super::super::cursor_rows::Descriptor<'plan, 'source>,
    support: &crate::formula_support::Support<'source>,
    computation: &Computation<'_, '_>,
    limits: &FormulaLimits,
    counters: &mut super::super::Counters,
) {
    let location = plan.location();
    let other =
        WitnessPlan::for_emission(descriptor, support, computation, limits, counters).unwrap();
    assert!(matches!(
        RowBinding::new(
            &other,
            row,
            Context::new(computation, limits, counters, location)
        ),
        Err(FormulaFailure::SupportRelation {
            error: zetesis_core::relation::Failure::Owner,
            ..
        })
    ));
    let stopped = FormulaLimits {
        max_work: counters.accounting.work,
        ..*limits
    };
    assert!(matches!(
        RowBinding::new(
            plan,
            row,
            Context::new(computation, &stopped, counters, location)
        ),
        Err(FormulaFailure::Limit {
            resource: FormulaResource::Work,
            ..
        })
    ));
    let limited = FormulaLimits {
        max_support_bytes: 0,
        ..*limits
    };
    assert!(matches!(
        RowBinding::new(
            plan,
            row,
            Context::new(computation, &limited, counters, location)
        ),
        Err(FormulaFailure::Limit {
            resource: FormulaResource::SupportBytes,
            limit: 0,
            ..
        })
    ));
}

#[test]
fn producer_witness_replay_preserves_every_typed_binding_and_order() {
    for workers in [1, 14] {
        let tasks = compare("d(1..32).e(1..32).out(X,Y):-d(X),e(Y),X<Y.", workers, true);
        assert_eq!(
            tasks, 14,
            "the actual selected source probe has fourteen blocks"
        );
        assert!(
            compare(
                "p(1,1).p(2,2).p(2,3).q(a;f(3)).out(X,Y):-p(X,X),q(Y).",
                workers,
                false
            ) > 0
        );
    }
}

#[test]
fn producer_witness_replay_preserves_empty_partition_outputs() {
    for workers in [1, 14] {
        assert!(compare("d(1..4).q(9..12).out(X,Y):-d(X),q(Y),X>Y.", workers, false) > 0);
    }
}

fn has_symbol(row: &[Value], name: &str) -> bool {
    row.iter()
        .any(|value| matches!(value, Value::Symbol(symbol) if symbol == name))
}

/// Move comparisons behind binds so a worker-pure comparison sits in the
/// residual suffix. The planner emits the comparison first; the owner then
/// filters it, because the worker skips the whole suffix.
fn comparisons_last(body: &mut Vec<crate::formula_ir::LiteralIr>) {
    let mut compares = Vec::new();
    let mut rest = Vec::new();
    for literal in body.drain(..) {
        if matches!(literal, crate::formula_ir::LiteralIr::Compare(_)) {
            compares.push(literal);
        } else {
            rest.push(literal);
        }
    }
    rest.extend(compares);
    *body = rest;
}

fn keep_body_order(_body: &mut Vec<crate::formula_ir::LiteralIr>) {}

/// The planner emits a worker-pure comparison before the residual binds, so the
/// worker filters it and replay never sees the rejected row. Place it after the
/// first bind and before the last: the suffix still contains it, and a miss
/// still has a bind ahead of it.
fn comparison_before_the_last_bind(body: &mut Vec<crate::formula_ir::LiteralIr>) {
    let compare_at = body
        .iter()
        .position(|literal| matches!(literal, crate::formula_ir::LiteralIr::Compare(_)))
        .unwrap_or_else(|| panic!("no comparison"));
    let compare = body.remove(compare_at);
    let last_bind = body
        .iter()
        .rposition(|literal| matches!(literal, crate::formula_ir::LiteralIr::Bind { .. }))
        .unwrap_or_else(|| panic!("no bind after the comparison"));
    body.insert(last_bind, compare);
}

fn open_source(
    source: &str,
    reorder: fn(&mut Vec<crate::formula_ir::LiteralIr>),
    run: impl for<'source> FnOnce(
        &'source crate::formula_ir::Prepared,
        &crate::formula_support::Support<'source>,
        &mut Computation<'_, 'source>,
        &mut crate::formula_support::Counters,
    ),
) {
    let mut prepared = testing::prepare(source);
    let rule = prepared
        .program
        .rules_without_facts_mut()
        .iter_mut()
        .find(|rule| {
            rule.body
                .iter()
                .any(|literal| matches!(literal, crate::formula_ir::LiteralIr::Compare(_)))
        })
        .unwrap_or_else(|| panic!("no comparison in {source}"));
    reorder(&mut rule.body);
    let program = prepared.program;
    let limits = prepared.limits;
    let location = prepared.location;
    let mut budget = prepared.budget;
    let mut counters = crate::formula_support::Counters::resume(
        prepared.accounting,
        crate::grounding_observer::Work::default(),
    );
    let mut catalog = crate::formula_support::build(
        prepared.catalog,
        &program,
        None,
        &limits,
        &mut budget,
        &mut counters,
        location,
    )
    .unwrap_or_else(|error| panic!("{source}: {error}"));
    let (completed, mut append) = catalog
        .split(&limits, &mut counters, location)
        .unwrap_or_else(|error| panic!("{source}: {error}"));
    let queries = completed
        .queries(crate::JoinStrategy::Indexed, &limits, &counters, location)
        .unwrap_or_else(|error| panic!("{source}: {error}"));
    let mut computation = Computation::new(&mut append, queries.support());
    run(&program, queries.support(), &mut computation, &mut counters);
}

fn replay_rows<'source>(
    source: &str,
    program: &'source crate::formula_ir::Prepared,
    support: &crate::formula_support::Support<'source>,
    computation: &mut Computation<'_, 'source>,
    counters: &mut crate::formula_support::Counters,
) -> Vec<(bool, Vec<Value>, u64)> {
    let rule = program
        .rules_without_facts()
        .iter()
        .find(|rule| {
            rule.body.iter().any(|literal| {
                matches!(
                    literal,
                    crate::formula_ir::LiteralIr::Compare(_)
                        | crate::formula_ir::LiteralIr::Bind { .. }
                )
            })
        })
        .unwrap_or_else(|| panic!("no residual literal in {source}"));
    let location = rule.location;
    let limits = FormulaLimits::default();
    let class = crate::formula_support::row_blocks::prime::classify_body(
        &rule.body,
        rule.body_variables,
        computation,
        &limits,
        counters,
        location,
    )
    .unwrap_or_else(|error| panic!("{source}: {error}"))
    .unwrap_or_else(|| panic!("prime declined {source}"));
    let skip = class.skip;
    let mut budget = testing::budget();
    let mut cursor = Join::rule(
        Ir::Source(rule),
        support,
        computation,
        &limits,
        &mut budget,
        counters,
    )
    .unwrap_or_else(|error| panic!("{source}: {error}"));
    let (rows, _) = with_source_workers(NonZeroUsize::new(1).unwrap(), || {
        accepted_rows(
            source,
            rule,
            &mut cursor,
            skip,
            Owner {
                support,
                computation,
                budget: &mut budget,
                counters,
                limits: &limits,
                location,
            },
        )
    });
    rows
}

struct Owner<'a, 'append, 'source> {
    support: &'a crate::formula_support::Support<'source>,
    computation: &'a mut Computation<'append, 'source>,
    budget: &'a mut crate::expansion::Budget,
    counters: &'a mut crate::formula_support::Counters,
    limits: &'a FormulaLimits,
    location: crate::ProgramSite,
}

fn accepted_rows<'source>(
    source: &str,
    rule: &'source crate::formula_ir::RuleIr,
    cursor: &mut Join<'_, 'source>,
    skip: crate::formula_support::row_blocks::prime::ResidualSkip,
    owner: Owner<'_, '_, 'source>,
) -> Vec<(bool, Vec<Value>, u64)> {
    let Owner {
        support,
        computation,
        budget,
        counters,
        limits,
        location,
    } = owner;
    let waiting = super::waiting_residuals(&rule.body);
    let execution = SourceExecution::new();
    let admitted = CursorRows::prepare(rule, cursor, computation, limits, counters)
        .unwrap_or_else(|error| panic!("{source}: {error}"))
        .unwrap_or_else(|| panic!("row blocks declined {source}"));
    let plan = WitnessPlan::new(
        admitted.descriptor(),
        support.relations(),
        support,
        computation,
        limits,
        counters,
    )
    .unwrap_or_else(|error| panic!("{source}: {error}"));
    let mut completed = coordinator::stage_witnesses(
        execution.executor().expect("one worker"),
        &plan,
        budget,
        Context::new(&*computation, limits, counters, location),
    )
    .unwrap_or_else(|error| panic!("{source}: {error}"));
    completed
        .attach_reservation(Context::new(&*computation, limits, counters, location))
        .unwrap_or_else(|error| panic!("{source}: {error}"));
    let mut replay = Replay::new(
        &plan,
        support,
        Context::new(&*computation, limits, counters, location),
    )
    .unwrap_or_else(|error| panic!("{source}: {error}"));
    let mut binding = None;
    let mut accepted = Vec::new();
    for batch in completed.results() {
        let mut selected = replay
            .batch(batch, limits, counters)
            .unwrap_or_else(|error| panic!("{source}: {error}"));
        loop {
            {
                let Some(row) = selected
                    .next(Context::new(&*computation, limits, counters, location))
                    .unwrap_or_else(|error| panic!("{source}: {error}"))
                else {
                    break;
                };
                if binding.is_none() {
                    binding = Some(
                        RowBinding::new(
                            &plan,
                            &row,
                            Context::new(&*computation, limits, counters, location),
                        )
                        .unwrap_or_else(|error| panic!("{source}: {error}")),
                    );
                }
                binding
                    .as_mut()
                    .expect("installed")
                    .read(
                        &row,
                        Context::new(&*computation, limits, counters, location),
                    )
                    .unwrap_or_else(|error| panic!("{source}: {error}"));
            }
            let before = counters.accounting.work;
            let accept = binding
                .as_mut()
                .expect("installed")
                .replay_residuals(
                    skip,
                    &waiting,
                    std::iter::empty(),
                    Context::new(computation, limits, counters, location),
                )
                .unwrap_or_else(|error| panic!("{source}: {error}"));
            accepted.push((
                accept,
                values(
                    binding.as_ref().expect("installed").assignment(),
                    computation,
                    location,
                ),
                counters.accounting.work - before,
            ));
        }
    }
    accepted
}

/// Each staged row, whether residual replay keeps it, and the work that replay charged.
fn residual_kept(source: &str, reorder: bool) -> Vec<(bool, Vec<Value>, u64)> {
    residual_ordered(
        source,
        if reorder {
            comparisons_last
        } else {
            keep_body_order
        },
    )
}

fn residual_ordered(
    source: &str,
    reorder: fn(&mut Vec<crate::formula_ir::LiteralIr>),
) -> Vec<(bool, Vec<Value>, u64)> {
    let mut kept = Vec::new();
    open_source(
        source,
        reorder,
        |program, support, computation, counters| {
            kept = replay_rows(source, program, support, computation, counters);
        },
    );
    kept
}

// Membership hides a second-loop inversion: the catalog still holds one `p`.
// Replay's boolean is the observable.
#[test]
fn a_deferred_symbol_comparison_keeps_a_row_only_when_its_worlds_match() {
    let kept = residual_kept(
        "aw(w1,n1). aw(w2,n2). rw(w1,r1). rw(w3,r3).\n\
         p(N,R) :- aw(V1,N), rw(V2,R), V1 = W, V2 = W.",
        false,
    );
    assert!(!kept.is_empty(), "{kept:?}");
    for (accept, row, _) in &kept {
        let shares = row.first() == row.get(2);
        assert_eq!(*accept, shares, "{row:?}");
    }
}

#[test]
fn a_comparison_inside_the_residual_suffix_rejects_the_other_symbol() {
    let kept = residual_kept(
        "aw(w1,n1). aw(w2,n2). rw(a,1). rw(b,2).\n\
         p(N,R,W) :- aw(V1,N), rw(V2,R), W = V1, V2 = a.",
        true,
    );
    assert!(
        kept.iter().any(|(_, row, _)| has_symbol(row, "b")),
        "{kept:?}"
    );
    assert!(kept.iter().any(|(accept, _, _)| *accept), "{kept:?}");
    for (accept, row, work) in &kept {
        assert_eq!(*accept, has_symbol(row, "a"), "{row:?}");
        // A kept row finishes the second visit. Nineteen is one evaluation of
        // this comparison; charging it again is a different receipt.
        assert_eq!(*work, 19, "{row:?}");
    }
}

#[test]
fn a_non_waiting_comparison_rejects_before_the_later_bind_is_charged() {
    let kept = residual_ordered(
        "aw(w1,n1). aw(w2,n2). rw(a,1). rw(b,2).\n\
         p(N,R,W,Q) :- aw(V1,N), rw(V2,R), W = V1, V2 = a, Q = V1.",
        comparison_before_the_last_bind,
    );
    let rejected = kept
        .iter()
        .filter(|(accept, _, _)| !*accept)
        .map(|(_, _, work)| *work)
        .max();
    let accepted = kept
        .iter()
        .filter(|(accept, _, _)| *accept)
        .map(|(_, _, work)| *work)
        .min();
    let (Some(rejected), Some(accepted)) = (rejected, accepted) else {
        panic!("need a rejected row and a kept row: {kept:?}");
    };
    assert!(rejected < accepted, "{kept:?}");
}

/// Admission of a symbol copy is prime. This plan is the same body with the
/// flag cleared, which is the non-prime gate in `replay_plan`.
#[test]
fn a_non_prime_plan_does_not_owner_replay_a_symbol_bind() {
    let mut replays = None;
    open_source(
        "aw(w1,n1). rw(a,1).\n p(N,R,W) :- aw(V,N), rw(S,R), W = V, S = a.",
        keep_body_order,
        |program, support, computation, counters| {
            let rule = program
                .rules_without_facts()
                .iter()
                .find(|rule| {
                    rule.body
                        .iter()
                        .any(|literal| matches!(literal, crate::formula_ir::LiteralIr::Bind { .. }))
                })
                .unwrap_or_else(|| panic!("no bind"));
            let limits = FormulaLimits::default();
            let mut budget = testing::budget();
            let mut cursor = Join::rule(
                Ir::Source(rule),
                support,
                computation,
                &limits,
                &mut budget,
                counters,
            )
            .unwrap_or_else(|error| panic!("{error}"));
            let admitted = CursorRows::prepare(rule, &mut cursor, computation, &limits, counters)
                .unwrap_or_else(|error| panic!("{error}"))
                .unwrap_or_else(|| panic!("row blocks declined"));
            let descriptor = crate::formula_support::row_blocks::cursor_rows::Descriptor {
                prime: false,
                ..admitted.descriptor()
            };
            let plan = WitnessPlan::new(
                descriptor,
                support.relations(),
                support,
                computation,
                &limits,
                counters,
            )
            .unwrap_or_else(|error| panic!("{error}"));
            replays = Some(
                super::super::owner_replays(&plan, computation, &limits, counters)
                    .unwrap_or_else(|error| panic!("{error}")),
            );
        },
    );
    assert_eq!(replays, Some(false));
}
