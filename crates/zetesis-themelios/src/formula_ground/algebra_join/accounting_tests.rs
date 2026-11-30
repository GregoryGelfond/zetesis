use super::*;
use crate::FormulaResource;
use crate::formula_support::testing::Fixture;
use crate::test_support::location;
use zetesis_algebra::{Cancellation, Stop};
use zetesis_core::{Atom, Predicate, Value};

fn fixture() -> Fixture {
    let predicate = Predicate::new("p", 1).unwrap();
    Fixture::from_atoms(
        [3, 1, 2].map(|value| Atom::new(predicate.clone(), vec![Value::Number(value)]).unwrap()),
        location(),
    )
}

fn live(computation: &Computation<'_, '_>) -> usize {
    let limits = FormulaLimits::default();
    let empty = computation.lease();
    limits.max_support_bytes - computation.allowance(&empty, &limits, location()).unwrap()
}

#[test]
fn vector_retains_exact_capacity_until_its_owner_drops() {
    fixture().with(location(), |_, computation, counters| {
        let baseline = counters.workspace_bytes();
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());
        let mut vector = Vector::new(&resources).unwrap();
        vector.push(7u32, &resources).unwrap();
        assert_eq!(
            resources.counters.borrow().workspace_bytes() - baseline,
            size_of::<Vector<u32>>() + vector.values.capacity() * size_of::<u32>()
        );
        drop(vector);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn vector_refuses_before_growing_beyond_the_named_allowance() {
    fixture().with(location(), |_, computation, counters| {
        let baseline = counters.workspace_bytes();
        let before = counters.accounting.work;
        let limit = live(computation) + size_of::<Vector<u32>>();
        let limits = FormulaLimits { max_support_bytes: limit, ..FormulaLimits::default() };
        let resources = Resources::new(computation, &limits, counters, location());
        let mut vector = Vector::new(&resources).unwrap();
        let error = vector.push(7u32, &resources).unwrap_err();
        assert!(matches!(error, FormulaFailure::Limit {resource: FormulaResource::SupportBytes, observed, limit: found, ..}
            if observed == limit as u128 + size_of::<u32>() as u128 && found == limit as u128));
        assert!(vector.is_empty());
        assert_eq!(vector.values.capacity(), 0);
        assert_eq!(resources.counters.borrow().accounting.work, before);
        drop(vector);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn map_records_addressable_capacity_after_actual_reservation() {
    fixture().with(location(), |_, computation, counters| {
        let baseline = counters.workspace_bytes();
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());
        let mut map = Map::new(&resources).unwrap();
        map.insert(3u32, 7u32, &resources).unwrap();
        assert_eq!(
            resources.counters.borrow().workspace_bytes() - baseline,
            size_of::<Map<u32, u32>>() + map.values.capacity() * size_of::<(u32, u32)>()
        );
        drop(map);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn map_observes_capacity_even_when_actual_reservation_is_refused() {
    fixture().with(location(), |_, computation, counters| {
        let baseline = counters.workspace_bytes();
        let external = live(computation);
        let limit = external + size_of::<Map<u32, u32>>() + size_of::<(u32, u32)>();
        let limits = FormulaLimits { max_support_bytes: limit, ..FormulaLimits::default() };
        let resources = Resources::new(computation, &limits, counters, location());
        let mut map = Map::new(&resources).unwrap();
        let error = map.insert(3u32, 7u32, &resources).unwrap_err();
        let bytes = size_of::<Map<u32, u32>>() + map.values.capacity() * size_of::<(u32, u32)>();
        assert!(matches!(error, FormulaFailure::Limit { resource: FormulaResource::SupportBytes, observed, limit: found, .. }
            if observed == (external + bytes) as u128 && found == limit as u128));
        assert!(map.values.is_empty());
        assert_eq!(resources.counters.borrow().workspace_bytes() - baseline, bytes);
        drop(map);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn radix_charges_initialization_count_prefix_and_scatter() {
    fixture().with(location(), |_, computation, counters| {
        let before = counters.accounting.work;
        let baseline = counters.workspace_bytes();
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());
        let order = radix_sort_keys(&[1, 0], 1, 2, 2, &resources).unwrap();
        assert_eq!(&*order, &[1, 0]);
        // Order reservation + two writes; scratch reservation + two cells +
        // resize visit; 256 count initializations + two counts + 256 prefix
        // visits + two scatters. Headers consume bytes, not work.
        assert_eq!(resources.counters.borrow().accounting.work - before, 523);
        assert_eq!(
            resources.counters.borrow().workspace_bytes() - baseline,
            size_of::<Vector<u32>>() + order.values.capacity() * size_of::<u32>()
        );
        for &row in order.iter() {
            assert!(row < 2);
        }
        assert!(resources.counters.borrow().workspace_bytes() > baseline);
        drop(order);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn radix_refusal_keeps_the_exact_completed_prefix_and_no_output() {
    fixture().with(location(), |_, computation, counters| {
        let before = counters.accounting.work;
        let baseline = counters.workspace_bytes();
        let limits = FormulaLimits { max_work: before + 521, ..FormulaLimits::default() };
        let resources = Resources::new(computation, &limits, counters, location());
        let error = radix_sort_keys(&[1, 0], 1, 2, 2, &resources).unwrap_err();
        assert!(matches!(error, FormulaFailure::Limit { resource: FormulaResource::Work, observed, limit, .. }
            if observed == u128::from(before) + 522 && limit == u128::from(before) + 521));
        assert_eq!(resources.counters.borrow().accounting.work, before + 521);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn radix_preserves_cancellation_and_releases_all_scratch() {
    fixture().with(location(), |_, computation, counters| {
        let before = counters.accounting.work;
        let baseline = counters.workspace_bytes();
        let cancellation = Cancellation::default();
        cancellation.cancel();
        counters.attach_test_control(&cancellation);
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());
        let error = radix_sort_keys(&[1, 0], 1, 2, 2, &resources).unwrap_err();
        assert_eq!(error.interruption(), Some(Stop::Cancelled));
        assert_eq!(resources.counters.borrow().accounting.work, before);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn zero_lane_order_retains_every_row_and_its_receipt() {
    fixture().with(location(), |_, computation, counters| {
        let before = counters.accounting.work;
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());
        let order = radix_sort_keys(&[], 0, 0, 3, &resources).unwrap();
        assert_eq!(&*order, &[0, 1, 2]);
        assert_eq!(resources.counters.borrow().accounting.work - before, 4);
    });
}

#[test]
fn cache_and_rank_loans_keep_one_payload_receipt() {
    fixture().with(location(), |support, computation, counters| {
        let guard = InternCacheGuard::new();
        let baseline = counters.workspace_bytes();
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());
        let mut terms = TermMap::for_support(support, &resources).unwrap();
        let predicate = Predicate::new("p", 1).unwrap();
        let table = term_table(
            support,
            (&predicate).into(),
            (0, None),
            1,
            &mut terms,
            &mut |amount| resources.charge(amount),
            &resources,
        )
        .unwrap()
        .unwrap();
        let ranks = terms
            .ranks_incremental(std::iter::once(table.column(0)), table.len(), &resources)
            .unwrap();
        let semantic: Vec<_> = ranks
            .sorted_keys
            .iter()
            .map(
                |&key| match terms.get(key, &resources).unwrap().unwrap().descriptor() {
                    zetesis_core::ValueNodeRef::Number(number) => number,
                    _ => panic!("numeric fixture"),
                },
            )
            .collect();
        assert_eq!(semantic, [1, 2, 3]);
        INTERN.with(|cell| {
            assert!(cell.borrow().sorted_keys.is_empty());
            assert!(matches!(cell.borrow().rank, RankTable::Empty));
        });
        let during = resources.counters.borrow().workspace_bytes();
        drop(ranks);
        let returned = resources.counters.borrow().workspace_bytes();
        assert_eq!(during - returned, size_of::<Ranks>());
        let ranks = terms
            .ranks_incremental(std::iter::once(table.column(0)), table.len(), &resources)
            .unwrap();
        assert_eq!(
            resources.counters.borrow().workspace_bytes(),
            returned + size_of::<Ranks>()
        );
        drop(ranks);
        drop(terms);
        drop(guard);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn refused_rank_rebuild_discards_incomplete_cache_and_leases() {
    fixture().with(location(), |support, computation, counters| {
        let guard = InternCacheGuard::new();
        let baseline = counters.workspace_bytes();
        let (terms, keys) = {
            let limits = FormulaLimits::default();
            let resources = Resources::new(computation, &limits, counters, location());
            let mut terms = TermMap::for_support(support, &resources).unwrap();
            let predicate = Predicate::new("p", 1).unwrap();
            let table = term_table(support,
(&predicate).into(),
(0, None),
1,
&mut terms,
&mut |amount| resources.charge(amount),
&resources).unwrap().unwrap();
            let keys = table.column(0)[..2].to_vec();
            drop(terms.ranks_incremental(std::iter::once(&keys[..1]), 1, &resources).unwrap());
            (terms, keys)
        };
        let before = counters.accounting.work;
        let limits = FormulaLimits { max_work: before + 6, ..FormulaLimits::default() };
        let resources = Resources::new(computation, &limits, counters, location());
        let Err(error) = terms.ranks_incremental(std::iter::once(keys.as_slice()), 2, &resources) else {
            panic!("rank rebuild must stop before sorting");
        };
        assert!(matches!(error, FormulaFailure::Limit { resource: FormulaResource::Work, observed, limit, .. }
            if observed == u128::from(before) + 7 && limit == u128::from(before) + 6));
        assert_eq!(resources.counters.borrow().accounting.work, before + 6);
        INTERN.with(|cell| { assert!(cell.borrow().sorted_keys.is_empty()); assert!(matches!(cell.borrow().rank, RankTable::Empty)); });
        drop(terms);
        drop(guard);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn scratch_initialization_refusal_admits_none_of_the_group() {
    fixture().with(location(), |_, computation, counters| {
        let before = counters.accounting.work;
        let baseline = counters.workspace_bytes();
        // Order allocation/writes cost 3; scratch reservation costs 1. Its
        // indivisible two-cell initialization plus visit requires three more.
        let limits = FormulaLimits { max_work: before + 5, ..FormulaLimits::default() };
        let resources = Resources::new(computation, &limits, counters, location());
        let error = radix_sort_keys(&[1, 0], 1, 2, 2, &resources).unwrap_err();
        assert!(matches!(error, FormulaFailure::Limit { resource: FormulaResource::Work, observed, limit, .. }
            if observed == u128::from(before) + 7 && limit == u128::from(before) + 5));
        assert_eq!(resources.counters.borrow().accounting.work, before + 4);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn count_initialization_refusal_admits_none_of_the_group() {
    fixture().with(location(), |_, computation, counters| {
        let before = counters.accounting.work;
        let baseline = counters.workspace_bytes();
        let limits = FormulaLimits { max_work: before + 8, ..FormulaLimits::default() };
        let resources = Resources::new(computation, &limits, counters, location());
        let error = radix_sort_keys(&[1, 0], 1, 2, 2, &resources).unwrap_err();
        assert!(matches!(error, FormulaFailure::Limit { resource: FormulaResource::Work, observed, limit, .. }
            if observed == u128::from(before) + 263 && limit == u128::from(before) + 8));
        assert_eq!(resources.counters.borrow().accounting.work, before + 7);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn one_less_than_count_initialization_still_admits_no_prefix() {
    fixture().with(location(), |_, computation, counters| {
        let before = counters.accounting.work;
        let limits = FormulaLimits { max_work: before + 262, ..FormulaLimits::default() };
        let resources = Resources::new(computation, &limits, counters, location());
        let error = radix_sort_keys(&[1, 0], 1, 2, 2, &resources).unwrap_err();
        assert!(matches!(error, FormulaFailure::Limit { resource: FormulaResource::Work, observed, limit, .. }
            if observed == u128::from(before) + 263 && limit == u128::from(before) + 262));
        assert_eq!(resources.counters.borrow().accounting.work, before + 7);
    });
}

#[test]
fn adopted_binding_columns_keep_the_same_payload_and_lease() {
    fixture().with(location(), |_, computation, counters| {
        let baseline = counters.workspace_bytes();
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());
        let mut columns = Columns::new(&resources).unwrap();
        columns.copy_column(&[1, 2], &resources).unwrap();
        columns.copy_column(&[3, 4], &resources).unwrap();
        let pointers = [columns[0].as_ptr(), columns[1].as_ptr()];
        let payload = columns.values.capacity() * size_of::<Vec<i32>>()
            + columns
                .iter()
                .map(|column| column.capacity() * size_of::<i32>())
                .sum::<usize>();
        let bindings = columns.bindings(&resources).unwrap().unwrap();
        assert_eq!(bindings.column(0).as_ptr(), pointers[0]);
        assert_eq!(bindings.column(1).as_ptr(), pointers[1]);
        assert_eq!(bindings.to_rows(), [vec![1, 3], vec![2, 4]]);
        assert_eq!(
            resources.counters.borrow().workspace_bytes() - baseline,
            payload + size_of::<OwnedBindings>()
        );
        drop(bindings);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn transferred_rows_release_only_discarded_inner_capacity() {
    fixture().with(location(), |_, computation, counters| {
        let baseline = counters.workspace_bytes();
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());
        let mut rows = Columns::new(&resources).unwrap();
        for value in [2i32, 1, 3] {
            let mut row = Vector::new(&resources).unwrap();
            row.push(value, &resources).unwrap();
            rows.push_vector(row, &resources).unwrap();
        }
        retain_rows(&mut rows.values, &mut |n| resources.charge(n), |row, _| {
            Ok(row[0] != 1)
        })
        .unwrap();
        rows.truncate(rows.len(), &resources).unwrap();
        assert_eq!(rows.values, [vec![2], vec![3]]);
        let expected = size_of::<Columns>()
            + rows.values.capacity() * size_of::<Vec<i32>>()
            + rows
                .iter()
                .map(|row| row.capacity() * size_of::<i32>())
                .sum::<usize>();
        assert_eq!(
            resources.counters.borrow().workspace_bytes() - baseline,
            expected
        );
        drop(rows);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn projection_preserves_complete_rows_and_releases_its_owner() {
    fixture().with(location(), |_, computation, counters| {
        let baseline = counters.workspace_bytes();
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());
        let table = Atoms::from_sorted_unique(vec![vec![1, 2, 3], vec![10, 20, 30]]).unwrap();
        let projected = project_slots(&table, &[1, 0], 2, &mut |n| resources.charge(n), &resources)
            .unwrap()
            .unwrap();
        assert_eq!(projected.to_rows(), [vec![10, 1], vec![20, 2], vec![30, 3]]);
        assert!(resources.counters.borrow().workspace_bytes() > baseline);
        drop(projected);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn connected_order_keeps_the_first_connected_occurrence() {
    fixture().with(location(), |_, computation, counters| {
        let baseline = counters.workspace_bytes();
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());
        let predicate = Predicate::new("p", 1).unwrap();
        let mut atoms = Vector::new(&resources).unwrap();
        for columns in [&[0][..], &[2, 3][..], &[0, 2][..]] {
            atoms
                .push(
                    PlannedAtom {
                        predicate: (&predicate).into(),
                        arity: columns.len(),
                        slots: Vector::default(),
                    },
                    &resources,
                )
                .unwrap();
            atoms
                .last_mut()
                .unwrap()
                .slots
                .copy_from_slice(columns, &resources)
                .unwrap();
        }
        let ordered = order_connected(atoms, &resources).unwrap().unwrap();
        let slots: Vec<_> = ordered
            .iter()
            .map(|atom| atom.slots.values.clone())
            .collect();
        assert_eq!(slots, [vec![0], vec![0, 2], vec![2, 3]]);
        drop(ordered);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn canonical_body_cache_reuses_capacity_with_live_loans() {
    let mut fixture = fixture();
    let pattern = zetesis_core::AtomPattern::new(
        Predicate::new("p", 1).unwrap(),
        vec![zetesis_core::Term::Variable(0)],
    )
    .unwrap();
    let pattern = fixture.pattern(&pattern, location());
    fixture.with(location(), |support, computation, counters| {
        let guard = InternCacheGuard::new();
        let baseline = counters.workspace_bytes();
        let limits = FormulaLimits::default();
        let resources = Resources::new(computation, &limits, counters, location());
        let predicate = pattern
            .resolve(support.components().unwrap())
            .unwrap()
            .predicate();
        let position = predicate
            .canonical_position()
            .expect("canonical test predicate");
        let mut terms = TermMap::for_support(support, &resources).unwrap();
        let first = term_table(
            support,
            predicate,
            (0, None),
            1,
            &mut terms,
            &mut |n| resources.charge(n),
            &resources,
        )
        .unwrap()
        .unwrap();
        let pointer =
            INTERN.with(|cell| cell.borrow().bodies.values[&position].columns[0].as_ptr());
        let retained = resources.counters.borrow().workspace_bytes();
        let second = term_table(
            support,
            predicate,
            (0, None),
            1,
            &mut terms,
            &mut |n| resources.charge(n),
            &resources,
        )
        .unwrap()
        .unwrap();
        assert_eq!(first, second);
        INTERN.with(|cell| {
            assert_eq!(
                cell.borrow().bodies.values[&position].columns[0].as_ptr(),
                pointer
            );
        });
        assert_eq!(resources.counters.borrow().workspace_bytes(), retained);
        drop(terms);
        drop(guard);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn lazy_resolution_uses_the_current_canonical_owner_total() {
    fixture().with(location(), |support, computation, counters| {
        let guard = InternCacheGuard::new();
        let baseline = counters.workspace_bytes();
        let (terms, key) = {
            let limits = FormulaLimits::default();
            let resources = Resources::new(computation, &limits, counters, location());
            let mut first = TermMap::for_support(support, &resources).unwrap();
            let predicate = Predicate::new("p", 1).unwrap();
            let table = term_table(support, (&predicate).into(), (0, None), 1, &mut first,
                &mut |n| resources.charge(n), &resources).unwrap().unwrap();
            let key = table.column(0)[0];
            drop(first);
            (TermMap::for_support(support, &resources).unwrap(), key)
        };
        let previous = live(computation);
        for value in 1000..2024 {
            computation.number(value, &FormulaLimits::default(), counters, location()).unwrap();
            if live(computation) > previous { break; }
        }
        let current = live(computation);
        assert!(current > previous, "the control must grow the actual canonical owner");
        let entry = size_of::<(i32, TermRef<'_>)>();
        let limits = FormulaLimits { max_support_bytes: current + entry - 1, ..FormulaLimits::default() };
        let resources = Resources::new(computation, &limits, counters, location());
        let error = terms.get(key, &resources).unwrap_err();
        assert!(matches!(error, FormulaFailure::Limit { resource: FormulaResource::SupportBytes, observed, limit, .. }
            if observed == (current + entry) as u128 && limit == (current + entry - 1) as u128));
        assert!(terms.resolved.borrow().values.is_empty());
        drop(terms);
        drop(guard);
        assert_eq!(resources.counters.borrow().workspace_bytes(), baseline);
    });
}

#[test]
fn recursive_hook_preserves_complete_families_and_receipts_at_each_worker_count() {
    use crate::formula_support::testing;
    use crate::formula_support::with_source_workers;
    use crate::test_support::answer_sets;
    use std::num::NonZeroUsize;

    let source = "edge(a,b). edge(b,c). reach(a,a). reach(X,Z) :- reach(X,Y), edge(Y,Z).";
    let facts = "edge(a,b). edge(b,c). reach(a,a). reach(a,b). reach(a,c).";
    let expected = crate::formula_ground::ground(testing::prepare(facts), None, None).unwrap();
    let expected_family = answer_sets(&expected.theory, &expected.atoms);
    let capture = |workers| {
        let before = TEST_EVALUATIONS.with(std::cell::Cell::get);
        let (grounded, _) = with_source_workers(NonZeroUsize::new(workers).unwrap(), || {
            crate::formula_ground::ground_retained(testing::prepare(source), None, false).unwrap()
        });
        let visits = TEST_EVALUATIONS.with(std::cell::Cell::get) - before;
        assert!(
            visits > 0,
            "recursive family did not enter the algebra hook"
        );
        assert_eq!(
            answer_sets(&grounded.compiled.theory, &grounded.compiled.atoms),
            expected_family
        );
        (grounded, visits)
    };
    let (single, single_visits) = capture(1);
    for workers in [4, 14] {
        let (parallel, visits) = capture(workers);
        assert_eq!(visits, single_visits);
        assert_eq!(parallel.accounting.work, single.accounting.work);
        assert_eq!(
            parallel.accounting.substitutions,
            single.accounting.substitutions
        );
        assert_eq!(parallel.compiled.expansion, single.compiled.expansion);
        assert_eq!(
            parallel.compiled.atoms.atoms(),
            single.compiled.atoms.atoms()
        );
        assert_eq!(
            parallel.compiled.theory.nodes(),
            single.compiled.theory.nodes()
        );
        assert_eq!(
            parallel.compiled.theory.operands(),
            single.compiled.theory.operands()
        );
        assert_eq!(
            parallel.compiled.theory.roots(),
            single.compiled.theory.roots()
        );
        assert_eq!(parallel.compiled.origins, single.compiled.origins);
    }
}
