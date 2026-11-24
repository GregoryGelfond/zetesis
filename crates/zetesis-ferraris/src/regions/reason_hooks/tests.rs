//! The capability adapters preserve one source debit and lazy `NoLog` behavior.
use super::*;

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
    let mut probe = Probe {
        remaining: &mut remaining,
        byte_limit: 0,
        peak: &mut peak,
    };
    probe.visit(&mut work).unwrap();
    probe.visit(&mut work).unwrap();
    assert_eq!(
        probe.visit(&mut work),
        Err(Refusal::Declined(Decline::Work))
    );
    assert_eq!(*probe.remaining, 0);
    assert_eq!(work.charged(), 2);
}

#[test]
fn global_refusal_preserves_the_unused_capture_allowance() {
    let mut work = Meter::local(1);
    let mut remaining = 3;
    let mut peak = 0;
    let mut probe = Probe {
        remaining: &mut remaining,
        byte_limit: 0,
        peak: &mut peak,
    };
    probe.visit(&mut work).unwrap();
    assert!(matches!(
        probe.visit(&mut work),
        Err(Refusal::Global(Failure::Stopped(Stop::WorkLimit)))
    ));
    assert_eq!(*probe.remaining, 2);
    assert_eq!(work.charged(), 1);
}

#[test]
fn nested_optional_allowances_share_each_successful_global_visit() {
    let mut work = Meter::local(10);
    let mut remaining = 1;
    let mut peak = 0;
    let mut probe = Probe {
        remaining: &mut remaining,
        byte_limit: 0,
        peak: &mut peak,
    };
    let mut inner = 0;
    assert_eq!(probe.visit_within(&mut work, &mut inner), Ok(false));
    assert_eq!(work.charged(), 0);
    inner = 2;
    assert_eq!(probe.visit_within(&mut work, &mut inner), Ok(true));
    assert_eq!(inner, 1);
    assert_eq!(work.charged(), 1);
    assert_eq!(
        probe.visit_within(&mut work, &mut inner),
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
    let mut probe = Probe {
        remaining: &mut remaining,
        byte_limit: 0,
        peak: &mut peak,
    };
    assert_eq!(
        probe.queue(0, 0, &mut work),
        Err(Refusal::Declined(Decline::Capacity))
    );
    assert_eq!(work.charged(), 1);
    assert_eq!(*probe.remaining, 1);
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
