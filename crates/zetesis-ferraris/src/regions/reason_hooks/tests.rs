//! The capability adapters preserve one source debit and lazy `NoLog` behavior.
use super::*;
use crate::regions::counters::{Counters, Initialized};
use crate::regions::reasons::Unexplained;
use zetesis_algebra::LocalQuota;

#[test]
fn ordinary_reason_builder_is_not_evaluated() {
    let mut work = Meter::local(0);
    NoLog
        .reason(&mut work, |_, _, _| panic!("NoLog must not build reasons"))
        .unwrap();
    assert_eq!(work.charged(), 0);
}

#[test]
fn capture_allowance_stops_before_the_next_global_debit() {
    let mut work = Meter::local(10);
    let mut remaining = 2;
    let mut peak = 0;
    let mut scope = Scope {
        remaining: &mut remaining,
        byte_limit: 0,
        peak: &mut peak,
    };
    scope.visit(&mut work).unwrap();
    scope.visit(&mut work).unwrap();
    assert_eq!(
        scope.visit(&mut work),
        Err(Refusal::Declined(Decline::Work))
    );
    assert_eq!(*scope.remaining, 0);
    assert_eq!(work.charged(), 2);
}

#[test]
fn global_refusal_preserves_the_unused_capture_allowance() {
    let mut work = Meter::local(1);
    let mut remaining = 3;
    let mut peak = 0;
    let mut scope = Scope {
        remaining: &mut remaining,
        byte_limit: 0,
        peak: &mut peak,
    };
    scope.visit(&mut work).unwrap();
    assert!(matches!(
        scope.visit(&mut work),
        Err(Refusal::Global(Failure::Stopped(Stop::WorkLimit)))
    ));
    assert_eq!(*scope.remaining, 2);
    assert_eq!(work.charged(), 1);
}

#[test]
fn nested_optional_allowances_share_each_successful_global_visit() {
    let mut work = Meter::local(10);
    let mut remaining = 1;
    let mut peak = 0;
    let mut scope = Scope {
        remaining: &mut remaining,
        byte_limit: 0,
        peak: &mut peak,
    };
    let mut inner = 0;
    assert_eq!(scope.visit_within(&mut work, &mut inner), Ok(false));
    assert_eq!(work.charged(), 0);
    inner = 2;
    assert_eq!(scope.visit_within(&mut work, &mut inner), Ok(true));
    assert_eq!(inner, 1);
    assert_eq!(work.charged(), 1);
    assert_eq!(
        scope.visit_within(&mut work, &mut inner),
        Err(Refusal::Declined(Decline::Work))
    );
    assert_eq!(inner, 1);
    assert_eq!(work.charged(), 1);
}

#[test]
fn queue_refusal_never_grows_retained_storage() {
    let mut work = Meter::local(10);
    let mut remaining = 2;
    let mut peak = 0;
    let mut scope = Scope {
        remaining: &mut remaining,
        byte_limit: 0,
        peak: &mut peak,
    };
    assert_eq!(
        scope.queue(0, 0, &mut work),
        Err(Refusal::Declined(Decline::Capacity))
    );
    assert_eq!(work.charged(), 1);
    assert_eq!(*scope.remaining, 1);
}

fn stale(value: usize) -> Counters<u16> {
    let mut counts = Counters::zeros(65);
    counts.add(64, value);
    counts
}

#[test]
fn ordinary_counts_are_read_and_updated_in_place() {
    let mut counts = stale(7);
    let mut work = Meter::local(0);
    assert_eq!(NoLog.neutral(&mut counts, 64, &mut work), Ok(7));
    assert_eq!(NoLog.count_neutral(&mut counts, 64, &mut work), Ok(8));
    assert_eq!(work.charged(), 0);
}

/// Run `touches` on a fresh probe over a stale cell with ten units of
/// allowance; returns what it read, the visits charged and the allowance left.
fn first_touches<R>(
    touches: impl FnOnce(&mut Probe<'_>, &mut Counters<u16>, &mut Meter<'_, LocalQuota>) -> R,
) -> (R, u64, u64) {
    let mut counts = stale(7);
    let mut initialized = Initialized::new(vec![0; 2]);
    let mut work = Meter::local(10);
    let (mut remaining, mut peak) = (10, 0);
    let mut probe = Probe {
        scope: Scope {
            remaining: &mut remaining,
            byte_limit: 0,
            peak: &mut peak,
        },
        initialized: &mut initialized,
    };
    let read = touches(&mut probe, &mut counts, &mut work);
    (read, work.charged(), remaining)
}

#[test]
fn a_first_touch_costs_one_visit() {
    let (_, charged, remaining) =
        first_touches(|probe, counts, work| probe.neutral(counts, 64, work));
    assert_eq!((charged, remaining), (1, 9));
}

#[test]
fn a_first_touch_reads_zero() {
    let (read, _, _) = first_touches(|probe, counts, work| probe.neutral(counts, 64, work));
    assert_eq!(read, Ok(0));
}

#[test]
fn a_touched_cell_costs_no_further_visit() {
    // The tag test of a later access rides on its event's own visit.
    let (reads, charged, _) = first_touches(|probe, counts, work| {
        [
            probe.neutral(counts, 64, work),
            probe.count_neutral(counts, 64, work),
            probe.neutral(counts, 64, work),
        ]
    });
    assert_eq!(reads, [Ok(0), Ok(1), Ok(1)]);
    assert_eq!(charged, 1);
}

#[test]
fn a_counted_first_touch_starts_from_zero() {
    let mut counts = stale(7);
    let mut initialized = Initialized::new(vec![0; 2]);
    let mut work = Meter::local(10);
    let (mut remaining, mut peak) = (10, 0);
    let mut probe = Probe {
        scope: Scope {
            remaining: &mut remaining,
            byte_limit: 0,
            peak: &mut peak,
        },
        initialized: &mut initialized,
    };
    assert_eq!(probe.count_neutral(&mut counts, 64, &mut work), Ok(1));
    assert_eq!(work.charged(), 1);
}

#[test]
fn an_exhausted_allowance_refuses_the_first_touch_unwritten() {
    let mut counts = stale(7);
    let mut initialized = Initialized::new(vec![0; 2]);
    let mut work = Meter::local(10);
    let (mut remaining, mut peak) = (0, 0);
    let mut probe = Probe {
        scope: Scope {
            remaining: &mut remaining,
            byte_limit: 0,
            peak: &mut peak,
        },
        initialized: &mut initialized,
    };
    assert_eq!(
        probe.count_neutral(&mut counts, 64, &mut work),
        Err(Refusal::Declined(Decline::Work))
    );
    assert_eq!((counts.get(64), work.charged()), (7, 0));
    assert_eq!(initialized.words_mut()[1], 0);
}

#[test]
fn a_global_refusal_leaves_the_first_touch_unwritten() {
    let mut counts = stale(7);
    let mut initialized = Initialized::new(vec![0; 2]);
    let mut work = Meter::local(0);
    let (mut remaining, mut peak) = (10, 0);
    let mut probe = Probe {
        scope: Scope {
            remaining: &mut remaining,
            byte_limit: 0,
            peak: &mut peak,
        },
        initialized: &mut initialized,
    };
    assert_eq!(
        probe.neutral(&mut counts, 64, &mut work),
        Err(Refusal::Global(Failure::Stopped(Stop::WorkLimit)))
    );
    assert_eq!((counts.get(64), remaining), (7, 10));
    assert_eq!(initialized.words_mut()[1], 0);
}

#[test]
fn logged_replay_reads_counts_through_its_probe_tags() {
    let mut counts = stale(7);
    let mut initialized = Initialized::new(vec![0; 2]);
    let mut work = Meter::local(10);
    let (mut remaining, mut peak) = (10, 0);
    let facts = Facts::new(1, 0, 0).unwrap();
    let mut log_work = Meter::local(u64::MAX);
    let mut log_remaining = u64::MAX;
    let mut log_peak = 0;
    let mut log = PackedReasons::new(
        facts.len(),
        1,
        &mut Event::new(&mut log_work, &mut log_remaining, 1 << 20, &mut log_peak),
    )
    .unwrap();
    let mut logged = Logged {
        probe: Probe {
            scope: Scope {
                remaining: &mut remaining,
                byte_limit: 0,
                peak: &mut peak,
            },
            initialized: &mut initialized,
        },
        log: &mut log,
        facts,
    };
    assert_eq!(logged.count_neutral(&mut counts, 64, &mut work), Ok(1));
    assert_eq!(logged.neutral(&mut counts, 64, &mut work), Ok(1));
    assert_eq!(work.charged(), 1);
    assert_eq!(initialized.words_mut()[1], 1);
}

fn logged_outcome(
    build: impl FnOnce(
        &mut PackedReasons,
        &mut Event<'_, '_, LocalQuota>,
        Facts,
    ) -> Result<(), Refusal<Stop>>,
) -> (Result<(), Refusal<Stop>>, PackedReasons) {
    let facts = Facts::new(2, 0, 0).unwrap();
    let mut setup = Meter::local(u64::MAX);
    let (mut setup_remaining, mut setup_peak) = (u64::MAX, 0);
    let mut log = PackedReasons::new(
        facts.len(),
        1,
        &mut Event::new(&mut setup, &mut setup_remaining, 1 << 20, &mut setup_peak),
    )
    .unwrap();
    let mut initialized = Initialized::default();
    let (mut remaining, mut peak) = (u64::MAX, 0);
    let mut work = Meter::local(u64::MAX);
    let result = Logged {
        probe: Probe {
            scope: Scope {
                remaining: &mut remaining,
                byte_limit: 1 << 20,
                peak: &mut peak,
            },
            initialized: &mut initialized,
        },
        log: &mut log,
        facts,
    }
    .reason(&mut work, build);
    (result, log)
}

#[test]
fn logged_replay_continues_past_an_unexplained_premise() {
    let (result, log) = logged_outcome(|log, event, _| log.rule(0, &[1], event));
    assert_eq!(result, Ok(()));
    let mut work = Meter::local(u64::MAX);
    let (mut remaining, mut peak) = (u64::MAX, 0);
    assert_eq!(
        log.cone(
            0,
            &mut Event::new(&mut work, &mut remaining, 1 << 20, &mut peak)
        ),
        Err(Refusal::Unexplained(Unexplained::MissingReason))
    );
}

#[test]
fn logged_replay_continues_past_an_over_width_cone() {
    let (result, _) = logged_outcome(|log, event, _| {
        log.assumption(1, 2, event)?;
        log.assumption(2, 4, event)?;
        log.rule(0, &[1, 2], event)
    });
    assert_eq!(result, Ok(()));
}

/// Every refusal once, by position. A new variant fails to compile in
/// `position`; listing it in `refusal` then fails the agreement test until
/// `REFUSAL_KINDS` covers it.
const REFUSAL_KINDS: usize = 8;

fn refusal(kind: usize) -> Option<Refusal<Stop>> {
    Some(match kind {
        0 => Refusal::Unexplained(Unexplained::Width),
        1 => Refusal::Unexplained(Unexplained::MissingReason),
        2 => Refusal::Declined(Decline::Work),
        3 => Refusal::Declined(Decline::Bytes),
        4 => Refusal::Declined(Decline::Capacity),
        5 => Refusal::Declined(Decline::NotInput),
        6 => Refusal::Declined(Decline::Unconditional),
        7 => Refusal::Global(Failure::Stopped(Stop::WorkLimit)),
        _ => return None,
    })
}

fn position(refusal: &Refusal<Stop>) -> usize {
    match refusal {
        Refusal::Unexplained(Unexplained::Width) => 0,
        Refusal::Unexplained(Unexplained::MissingReason) => 1,
        Refusal::Declined(Decline::Work) => 2,
        Refusal::Declined(Decline::Bytes) => 3,
        Refusal::Declined(Decline::Capacity) => 4,
        Refusal::Declined(Decline::NotInput) => 5,
        Refusal::Declined(Decline::Unconditional) => 6,
        Refusal::Global(_) => 7,
    }
}

/// Whether a replacement of a published fact that ends in `refusal` forgets
/// the fact's earlier cone.
fn replacement_forgets(refusal: Refusal<Stop>) -> bool {
    let mut work = Meter::local(u64::MAX);
    let (mut remaining, mut peak) = (u64::MAX, 0);
    let mut event = Event::new(&mut work, &mut remaining, 1 << 20, &mut peak);
    let mut log = PackedReasons::new(1, 1, &mut event).unwrap();
    log.axiom(0, &mut event).unwrap();
    assert!(
        log.replace_with(0, &mut event, |_, _| Err(refusal))
            .is_err()
    );
    matches!(
        log.cone(0, &mut event),
        Err(Refusal::Unexplained(Unexplained::MissingReason))
    )
}

#[test]
fn the_replay_continues_past_exactly_the_refusals_replacement_forgets() {
    // Continuing is sound only because the replay goes on after a fact
    // exactly when a requirement it would have tightened is forgotten.
    assert_eq!(refusal(REFUSAL_KINDS), None);
    for kind in 0..REFUSAL_KINDS {
        let listed = || refusal(kind).expect("every kind below the bound is listed");
        assert_eq!(position(&listed()), kind);
        let (continued, _) = logged_outcome(|_, _, _| Err(listed()));
        assert_eq!(
            continued.is_ok(),
            replacement_forgets(listed()),
            "{:?}",
            listed()
        );
    }
}

#[test]
fn logged_replay_still_ends_on_exhausted_work() {
    let (result, _) = logged_outcome(|_, _, _| Err(Refusal::Declined(Decline::Work)));
    assert_eq!(result, Err(Refusal::Declined(Decline::Work)));
}

#[test]
fn fact_ranges_are_disjoint_and_check_the_final_slot() {
    let facts = Facts::new(3, 2, 2).unwrap();
    assert_eq!((Facts::node(0, false), Facts::node(2, true)), (0, 5));
    assert_eq!((facts.atom(0, false), facts.atom(1, true)), (6, 9));
    assert_eq!(
        (facts.requirement(0, false), facts.requirement(1, true)),
        (10, 13)
    );
    assert_eq!((facts.contradiction(), facts.len()), (14, 15));
    assert!(matches!(
        Facts::new(usize::MAX, 0, 0),
        Err(Stop::StorageLimit)
    ));
    assert!(matches!(
        Facts::new(0, usize::MAX, 0),
        Err(Stop::StorageLimit)
    ));
    assert!(matches!(
        Facts::new(0, 0, usize::MAX),
        Err(Stop::StorageLimit)
    ));
}
