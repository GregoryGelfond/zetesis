//! The plan orders every process of a run, warmups first, systems turning.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use zetesis_bench::measure::{Plan, Planned};
use zetesis_bench::report::Role;

/// The processes of the plan of a run of these sizes, in order.
fn planned(warmups: u32, rounds: NonZeroU32, cases: usize, systems: usize) -> Vec<Planned> {
    Plan::new(warmups, rounds, cases, systems)
        .unwrap()
        .collect()
}

/// Every shape of run up to these sizes, so that each proposition below is
/// checked exhaustively over them.
fn shapes() -> impl Iterator<Item = (u32, NonZeroU32, usize, usize)> {
    (0..=2).flat_map(|warmups| {
        (1..=4).flat_map(move |rounds| {
            (0..=3).flat_map(move |cases| {
                (1..=3)
                    .map(move |systems| (warmups, NonZeroU32::new(rounds).unwrap(), cases, systems))
            })
        })
    })
}

#[test]
fn a_plan_holds_each_process_exactly_once() {
    for (warmups, rounds, cases, systems) in shapes() {
        let planned = planned(warmups, rounds, cases, systems);
        let distinct: BTreeSet<_> = planned.iter().copied().collect();
        let expected = (warmups + rounds.get()) as usize * cases * systems;
        assert_eq!(
            planned.len(),
            expected,
            "{warmups} {rounds} {cases} {systems}"
        );
        assert_eq!(
            distinct.len(),
            expected,
            "{warmups} {rounds} {cases} {systems}"
        );
    }
}

#[test]
fn a_plan_s_length_is_the_number_of_processes_it_has_left() {
    for (warmups, rounds, cases, systems) in shapes() {
        let mut plan = Plan::new(warmups, rounds, cases, systems).unwrap();
        for left in (0..=plan.len()).rev() {
            assert_eq!(plan.len(), left, "{warmups} {rounds} {cases} {systems}");
            assert_eq!(plan.next().is_some(), left > 0);
        }
    }
}

#[test]
fn a_plan_whose_processes_cannot_be_counted_is_refused() {
    assert!(Plan::new(u32::MAX, NonZeroU32::MAX, usize::MAX, 2).is_none());
}

#[test]
fn every_planned_process_is_within_the_run() {
    for (warmups, rounds, cases, systems) in shapes() {
        for process in planned(warmups, rounds, cases, systems) {
            let last = match process.role {
                Role::Warmup => warmups,
                Role::Measured => rounds.get(),
            };
            assert!(process.case < cases && process.system < systems);
            assert!((1..=last).contains(&process.round), "{process:?}");
        }
    }
}

#[test]
fn warmups_precede_measured_rounds() {
    for (warmups, rounds, cases, systems) in shapes() {
        let planned = planned(warmups, rounds, cases, systems);
        let first_measured = planned
            .iter()
            .position(|process| process.role == Role::Measured)
            .unwrap_or(planned.len());
        assert!(
            planned[first_measured..]
                .iter()
                .all(|process| process.role == Role::Measured)
        );
    }
}

#[test]
fn rounds_run_in_order() {
    for (warmups, rounds, cases, systems) in shapes() {
        let planned = planned(warmups, rounds, cases, systems);
        let keys: Vec<_> = planned.iter().map(|p| (p.role, p.round)).collect();
        assert!(keys.windows(2).all(|pair| pair[0] <= pair[1]));
    }
}

#[test]
fn a_case_runs_every_system_before_the_next_case() {
    for (warmups, rounds, cases, systems) in shapes() {
        let planned = planned(warmups, rounds, cases, systems);
        for chunk in planned.chunks(systems) {
            let systems_run: BTreeSet<_> = chunk.iter().map(|p| p.system).collect();
            assert!(chunk.iter().all(|p| p.case == chunk[0].case));
            assert_eq!(systems_run.len(), systems);
        }
    }
}

#[test]
fn cases_keep_the_batch_order_in_each_round() {
    for (warmups, rounds, cases, systems) in shapes().filter(|shape| shape.2 > 0) {
        let planned = planned(warmups, rounds, cases, systems);
        for round in planned.chunks(cases * systems) {
            let order: Vec<_> = round.chunks(systems).map(|c| c[0].case).collect();
            assert_eq!(order, (0..cases).collect::<Vec<_>>());
        }
    }
}

#[test]
fn the_first_system_turns_by_one_place_each_round() {
    for (warmups, rounds, cases, systems) in shapes().filter(|shape| shape.2 > 0) {
        let planned = planned(warmups, rounds, cases, systems);
        let firsts: Vec<_> = planned
            .chunks(cases * systems)
            .map(|round| round[0].system)
            .collect();
        let expected: Vec<_> = (0..firsts.len()).map(|turn| turn % systems).collect();
        assert_eq!(firsts, expected);
    }
}

#[test]
fn over_as_many_rounds_as_systems_each_runs_once_in_each_place() {
    let planned = planned(0, NonZeroU32::new(3).unwrap(), 1, 3);
    let places: Vec<Vec<usize>> = planned
        .chunks(3)
        .map(|round| round.iter().map(|p| p.system).collect())
        .collect();
    assert_eq!(places, [[0, 1, 2], [1, 2, 0], [2, 0, 1]]);
}

#[test]
fn two_systems_alternate() {
    let planned = planned(1, NonZeroU32::new(2).unwrap(), 1, 2);
    let firsts: Vec<_> = planned.chunks(2).map(|round| round[0].system).collect();
    assert_eq!(firsts, [0, 1, 0]);
}
