use super::*;
use crate::FormulaResource;
use crate::formula_support::testing::Fixture;
use crate::test_support::location;
use zetesis_algebra::{Cancellation, Stop};
use zetesis_core::{Atom, Predicate, Value};

fn fixture() -> Fixture {
    let predicate = Predicate::new("p", 1).unwrap();
    Fixture::from_atoms(
        // Three values admitted in order need two adjacent conversion reads.
        // This retains a genuine partial-prefix refusal at a one-read limit.
        [1, 2, 3].map(|value| Atom::new(predicate.clone(), vec![Value::Number(value)]).unwrap()),
        location(),
    )
}

fn work_refusal(error: &FormulaFailure, before: u64) {
    assert!(matches!(error, FormulaFailure::Limit {
        resource: FormulaResource::Work,
        observed,
        limit,
        location: site,
    } if *observed == u128::from(before) + 2
        && *limit == u128::from(before) + 1
        && *site == location()));
}

#[test]
fn term_table_forwards_partial_work_refusal_without_declining() {
    fixture().with(location(), |support, computation, storage_counters| {
        let _intern = InternCacheGuard::new();
        let storage_limits = FormulaLimits::default();
        let resources = Resources::new(computation, &storage_limits, storage_counters, location());
        // Isolate the existing child callback receipt from newly admitted
        // cache/copy storage work. Production supplies this same account for
        // both; the accounting tests below check their combined receipt.
        let mut callback_counters = Counters::default();
        let counters = &mut callback_counters;
        let predicate = Predicate::new("p", 1).unwrap();
        let mut terms = TermMap::for_support(support, &resources).unwrap();
        let before = counters.accounting.work;
        let limits = FormulaLimits {
            max_work: before + 1,
            ..FormulaLimits::default()
        };
        let result = term_table(
            support,
            (&predicate).into(),
            (0, None),
            1,
            &mut terms,
            &mut |amount| charge(counters, &limits, location(), amount),
            &resources,
        );
        work_refusal(&result.unwrap_err(), before);
        assert_eq!(counters.accounting.work, before + 1);
    });
}

#[test]
fn term_table_charges_its_conversion_and_preserves_complete_values() {
    fixture().with(location(), |support, computation, storage_counters| {
        let _intern = InternCacheGuard::new();
        let storage_limits = FormulaLimits::default();
        let resources = Resources::new(computation, &storage_limits, storage_counters, location());
        // Isolate the existing child callback receipt from newly admitted
        // cache/copy storage work. Production supplies this same account for
        // both; the accounting tests below check their combined receipt.
        let mut callback_counters = Counters::default();
        let counters = &mut callback_counters;
        let predicate = Predicate::new("p", 1).unwrap();
        let mut terms = TermMap::for_support(support, &resources).unwrap();
        let before = counters.accounting.work;
        let table = term_table(
            support,
            (&predicate).into(),
            (0, None),
            1,
            &mut terms,
            &mut |amount| charge(counters, &FormulaLimits::default(), location(), amount),
            &resources,
        )
        .unwrap()
        .unwrap();
        assert_eq!(counters.accounting.work, before + 2);
        let mut values: Vec<_> = table
            .column(0)
            .iter()
            .map(
                |&key| match terms.get(key, &resources).unwrap().unwrap().descriptor() {
                    zetesis_core::ValueNodeRef::Number(value) => value,
                    _ => panic!("numeric fixture"),
                },
            )
            .collect();
        values.sort_unstable();
        assert_eq!(values, vec![1, 2, 3]);
    });
}

#[test]
fn intermediate_conversion_retains_only_completed_work_on_refusal() {
    fixture().with(location(), |_, computation, storage_counters| {
        let storage_limits = FormulaLimits::default();
        let resources = Resources::new(computation, &storage_limits, storage_counters, location());

        let bindings = Bindings::from_columns(vec![vec![2, 1]]).unwrap();
        let mut counters = Counters::default();
        let limits = FormulaLimits {
            max_work: 1,
            ..FormulaLimits::default()
        };
        let result = bindings_to_atoms(
            &bindings,
            &mut |amount| charge(&mut counters, &limits, location(), amount),
            &resources,
        );
        work_refusal(&result.unwrap_err(), 0);
        assert_eq!(counters.accounting.work, 1);

        let mut counters = Counters::default();
        let table = bindings_to_atoms(
            &bindings,
            &mut |amount| charge(&mut counters, &FormulaLimits::default(), location(), amount),
            &resources,
        )
        .unwrap();
        assert_eq!(table.to_rows(), vec![vec![1], vec![2]]);
        assert_eq!(counters.accounting.work, 3);
    });
}

#[test]
fn both_conversions_preserve_the_typed_cancellation() {
    fixture().with(location(), |_, computation, storage_counters| {
        let storage_limits = FormulaLimits::default();
        let resources = Resources::new(computation, &storage_limits, storage_counters, location());

        let cancellation = Cancellation::default();
        cancellation.cancel();
        let mut counters = Counters::default();
        counters.attach_test_control(&cancellation);
        let bindings = Bindings::from_columns(vec![vec![2, 1]]).unwrap();
        let error = bindings_to_atoms(
            &bindings,
            &mut |amount| charge(&mut counters, &FormulaLimits::default(), location(), amount),
            &resources,
        )
        .unwrap_err();
        assert_eq!(error.interruption(), Some(Stop::Cancelled));
        assert_eq!(counters.accounting.work, 0);

        fixture().with(location(), |support, computation, storage_counters| {
            let _intern = InternCacheGuard::new();
            let storage_limits = FormulaLimits::default();
            let resources =
                Resources::new(computation, &storage_limits, storage_counters, location());
            // Isolate the existing child callback receipt from newly admitted
            // cache/copy storage work. Production supplies this same account for
            // both; the accounting tests below check their combined receipt.
            let mut callback_counters = Counters::default();
            let counters = &mut callback_counters;
            counters.attach_test_control(&cancellation);
            let before = counters.accounting.work;
            let predicate = Predicate::new("p", 1).unwrap();
            let mut terms = TermMap::for_support(support, &resources).unwrap();
            let error = term_table(
                support,
                (&predicate).into(),
                (0, None),
                1,
                &mut terms,
                &mut |amount| charge(counters, &FormulaLimits::default(), location(), amount),
                &resources,
            )
            .unwrap_err();
            assert_eq!(error.interruption(), Some(Stop::Cancelled));
            assert_eq!(counters.accounting.work, before);
        });
    });
}

#[test]
fn positive_join_propagates_a_second_source_table_refusal() {
    fixture().with(location(), |support, computation, storage_counters| {
        let _intern = InternCacheGuard::new();
        let storage_limits = FormulaLimits::default();
        let resources = Resources::new(computation, &storage_limits, storage_counters, location());
        // Isolate the existing child callback receipt from newly admitted
        // cache/copy storage work. Production supplies this same account for
        // both; the accounting tests below check their combined receipt.
        let mut callback_counters = Counters::default();
        let counters = &mut callback_counters;
        let predicate = Predicate::new("p", 1).unwrap();
        let make_atom = || {
            let mut slots = Vector::default();
            slots.push(0, &resources).unwrap();
            PlannedAtom {
                predicate: (&predicate).into(),
                arity: 1,
                slots,
            }
        };
        let atoms = [make_atom(), make_atom()];
        let mut terms = TermMap::for_support(support, &resources).unwrap();
        let before = counters.accounting.work;
        let limits = FormulaLimits {
            max_work: before + 3,
            ..FormulaLimits::default()
        };
        let error = join_atoms(
            &atoms,
            &[(0, None), (0, None)],
            support,
            &mut terms,
            &mut |amount| charge(counters, &limits, location(), amount),
            &resources,
        )
        .unwrap_err();
        work_refusal(&error, before + 2);
        assert_eq!(counters.accounting.work, before + 3);
    });
}

#[test]
fn negative_filter_propagates_its_source_table_refusal() {
    fixture().with(location(), |support, computation, storage_counters| {
        let _intern = InternCacheGuard::new();
        let storage_limits = FormulaLimits::default();
        let resources = Resources::new(computation, &storage_limits, storage_counters, location());
        // Isolate the existing child callback receipt from newly admitted
        // cache/copy storage work. Production supplies this same account for
        // both; the accounting tests below check their combined receipt.
        let mut callback_counters = Counters::default();
        let counters = &mut callback_counters;
        let predicate = Predicate::new("p", 1).unwrap();
        let mut plan = Plan {
            width: 1,
            atoms: Vector::default(),
            compares: Vector::default(),
            negated: Vector::default(),
            _header: resources.header(size_of::<Plan<'_>>()).unwrap(),
        };
        let mut slots = Vector::default();
        slots.push(0, &resources).unwrap();
        plan.negated
            .push(
                Negated {
                    occurrence: 0,
                    predicate: (&predicate).into(),
                    slots,
                },
                &resources,
            )
            .unwrap();
        let bindings = Bindings::empty(1);
        let mut terms = TermMap::for_support(support, &resources).unwrap();
        let before = counters.accounting.work;
        let limits = FormulaLimits {
            max_work: before + 1,
            ..FormulaLimits::default()
        };
        let error = apply_residuals(
            &bindings,
            &plan,
            support,
            &mut terms,
            &[],
            &mut |amount| charge(counters, &limits, location(), amount),
            &resources,
        )
        .unwrap_err();
        work_refusal(&error, before);
        assert_eq!(counters.accounting.work, before + 1);
    });
}

/// Positions sorted by their rank lanes, ties by position: the order
/// the row-width radix sort must reproduce.
fn reference(keys: &[u32], arity: usize) -> Vec<u32> {
    let len = keys.len() / arity;
    let mut order: Vec<u32> = (0..u32::try_from(len).unwrap()).collect();
    order.sort_by(|&left, &right| {
        let row = |position: u32| {
            let start = position as usize * arity;
            &keys[start..start + arity]
        };
        row(left).cmp(row(right)).then(left.cmp(&right))
    });
    order
}

#[test]
fn row_width_radix_matches_a_stable_lexicographic_sort() {
    fixture().with(location(), |_support, computation, counters| {
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());

        let mut state = 0x9e37_79b9_u32;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state
        };
        for (arity, bound) in [(1, 1), (1, 7), (2, 300), (2, 70_000), (3, 5), (8, 1 << 24)] {
            for len in [0usize, 1, 2, 17, 1000] {
                let keys: Vec<u32> = (0..len * arity)
                    .map(|_| next() % u32::try_from(bound).unwrap())
                    .collect();
                assert_eq!(
                    radix_sort_keys(&keys, arity, bound, len, &resources)
                        .unwrap()
                        .values,
                    reference(&keys, arity),
                    "arity {arity}, bound {bound}, len {len}"
                );
            }
        }
    });
}

#[test]
fn rank_tables_agree_dense_and_sparse() {
    fixture().with(location(), |_support, computation, counters| {
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());

        let dense_keys = [5, 0, 9, 3];
        let sparse_keys = [i32::MIN, 40_000_000, 7];
        let dense = RankTable::from_sorted(&dense_keys, &resources).unwrap();
        let sparse = RankTable::from_sorted(&sparse_keys, &resources).unwrap();
        assert!(matches!(dense, RankTable::Dense(_)));
        assert!(matches!(sparse, RankTable::Sparse(_)));
        for (rank, &key) in dense_keys.iter().enumerate() {
            assert_eq!(dense.get(key), Some(u32::try_from(rank).unwrap()));
        }
        for (rank, &key) in sparse_keys.iter().enumerate() {
            assert_eq!(sparse.get(key), Some(u32::try_from(rank).unwrap()));
        }
        assert_eq!(dense.get(4), None);
        assert_eq!(dense.get(1_000_000), None);
        assert_eq!(sparse.get(8), None);
        assert_eq!(RankTable::Empty.get(0), None);
    });
}

#[test]
fn zero_rank_lanes_preserve_every_row() {
    fixture().with(location(), |_support, computation, counters| {
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());

        for len in [0, 1, 2, 17] {
            assert_eq!(
                radix_sort_keys(&[], 0, 0, len, &resources).unwrap().values,
                (0..u32::try_from(len).unwrap()).collect::<Vec<_>>()
            );
        }
    });
}

fn rejected_plan(resources: &Resources<'_, '_, '_>) -> Plan<'static> {
    let mut plan = Plan {
        width: 2,
        atoms: Vector::default(),
        compares: Vector::default(),
        negated: Vector::default(),
        _header: resources.header(size_of::<Plan<'_>>()).unwrap(),
    };
    plan.compares
        .push(
            Compare {
                left: 0,
                right: 1,
                relation: Relation::Neq,
            },
            resources,
        )
        .unwrap();
    plan
}

#[test]
fn rejected_residuals_charge_candidates_and_tests() {
    fixture().with(location(), |support, computation, storage_counters| {
        let _intern = InternCacheGuard::new();
        let storage_limits = FormulaLimits::default();
        let resources = Resources::new(computation, &storage_limits, storage_counters, location());
        // Isolate the existing child callback receipt from newly admitted
        // cache/copy storage work. Production supplies this same account for
        // both; the accounting tests below check their combined receipt.
        let mut callback_counters = Counters::default();
        let counters = &mut callback_counters;
        let bindings = Bindings::from_columns(vec![vec![1, 2, 3], vec![1, 2, 3]]).unwrap();
        let mut terms = TermMap::for_support(support, &resources).unwrap();
        let before = counters.accounting.work;
        let result = apply_residuals(
            &bindings,
            &rejected_plan(&resources),
            support,
            &mut terms,
            &[],
            &mut |amount| charge(counters, &FormulaLimits::default(), location(), amount),
            &resources,
        )
        .unwrap()
        .unwrap();
        assert!(result.is_empty());
        assert_eq!(counters.accounting.work - before, 6);
    });
}

#[test]
fn rejected_residuals_preserve_partial_work_refusal() {
    fixture().with(location(), |support, computation, storage_counters| {
        let _intern = InternCacheGuard::new();
        let storage_limits = FormulaLimits::default();
        let resources = Resources::new(computation, &storage_limits, storage_counters, location());
        // Isolate the existing child callback receipt from newly admitted
        // cache/copy storage work. Production supplies this same account for
        // both; the accounting tests below check their combined receipt.
        let mut callback_counters = Counters::default();
        let counters = &mut callback_counters;
        let bindings = Bindings::from_columns(vec![vec![1, 2, 3], vec![1, 2, 3]]).unwrap();
        let mut terms = TermMap::for_support(support, &resources).unwrap();
        let before = counters.accounting.work;
        let limits = FormulaLimits {
            max_work: before + 1,
            ..FormulaLimits::default()
        };
        let error = apply_residuals(
            &bindings,
            &rejected_plan(&resources),
            support,
            &mut terms,
            &[],
            &mut |amount| charge(counters, &limits, location(), amount),
            &resources,
        )
        .unwrap_err();
        work_refusal(&error, before);
        assert_eq!(counters.accounting.work, before + 1);
    });
}

#[test]
fn rejected_residuals_preserve_cancellation() {
    fixture().with(location(), |support, computation, storage_counters| {
        let _intern = InternCacheGuard::new();
        let storage_limits = FormulaLimits::default();
        let resources = Resources::new(computation, &storage_limits, storage_counters, location());
        // Isolate the existing child callback receipt from newly admitted
        // cache/copy storage work. Production supplies this same account for
        // both; the accounting tests below check their combined receipt.
        let mut callback_counters = Counters::default();
        let counters = &mut callback_counters;
        let cancellation = Cancellation::default();
        cancellation.cancel();
        counters.attach_test_control(&cancellation);
        let before = counters.accounting.work;
        let bindings = Bindings::from_columns(vec![vec![1], vec![1]]).unwrap();
        let mut terms = TermMap::for_support(support, &resources).unwrap();
        let error = apply_residuals(
            &bindings,
            &rejected_plan(&resources),
            support,
            &mut terms,
            &[],
            &mut |amount| charge(counters, &FormulaLimits::default(), location(), amount),
            &resources,
        )
        .unwrap_err();
        assert_eq!(error.interruption(), Some(Stop::Cancelled));
        assert_eq!(counters.accounting.work, before);
    });
}

#[test]
fn residuals_preserve_short_circuit_and_retained_order() {
    fixture().with(location(), |support, computation, storage_counters| {
        let _intern = InternCacheGuard::new();
        let storage_limits = FormulaLimits::default();
        let resources = Resources::new(computation, &storage_limits, storage_counters, location());
        // Isolate the existing child callback receipt from newly admitted
        // cache/copy storage work. Production supplies this same account for
        // both; the accounting tests below check their combined receipt.
        let mut callback_counters = Counters::default();
        let counters = &mut callback_counters;
        let bindings = Bindings::from_columns(vec![vec![1, 2, 3, 4], vec![1, 1, 3, 2]]).unwrap();
        let mut plan = rejected_plan(&resources);
        plan.compares
            .push(
                Compare {
                    left: 0,
                    right: 0,
                    relation: Relation::Eq,
                },
                &resources,
            )
            .unwrap();
        let mut terms = TermMap::for_support(support, &resources).unwrap();
        let before = counters.accounting.work;
        let result = apply_residuals(
            &bindings,
            &plan,
            support,
            &mut terms,
            &[],
            &mut |amount| charge(counters, &FormulaLimits::default(), location(), amount),
            &resources,
        )
        .unwrap()
        .unwrap();
        assert_eq!(result.to_rows(), vec![vec![2, 1], vec![4, 2]]);
        // Four candidates; four first tests; two second tests; two output rows.
        assert_eq!(counters.accounting.work - before, 12);
    });
}

#[test]
fn metered_membership_matches_the_complete_relation() {
    let table = Atoms::from_sorted_unique(vec![vec![1, 1, 2, 4], vec![1, 3, 0, 5]]).unwrap();
    for left in 0..6 {
        for right in 0..7 {
            let key = [left, right];
            let mut reads = 0;
            let found = table
                .contains_with(&key, &mut |amount| {
                    reads += amount;
                    Ok::<(), FormulaFailure>(())
                })
                .unwrap();
            assert_eq!(found, table.contains(&key));
            assert!(reads > 0);
        }
    }
}

#[test]
fn metered_membership_stops_at_the_first_refused_comparison() {
    let table = Atoms::from_sorted_unique(vec![vec![1, 2, 3, 4, 5]]).unwrap();
    let mut counters = Counters::default();
    let limits = FormulaLimits {
        max_work: 1,
        ..FormulaLimits::default()
    };
    let error = table
        .contains_with(&[0], &mut |amount| {
            charge(&mut counters, &limits, location(), amount)
        })
        .unwrap_err();
    work_refusal(&error, 0);
    assert_eq!(counters.accounting.work, 1);
}

#[test]
fn stable_row_compaction_keeps_duplicates_and_order() {
    let mut rows = vec![vec![2], vec![1], vec![2], vec![3], vec![2]];
    retain_rows(&mut rows, &mut |_| Ok(()), |row, _| Ok(row[0] != 1)).unwrap();
    assert_eq!(rows, vec![vec![2], vec![2], vec![3], vec![2]]);
}
