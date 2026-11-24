use super::*;

fn seeded() -> PackedReasons {
    let mut work = Meter::local(u64::MAX);
    let mut remaining = u64::MAX;
    let mut peak = 0;
    let mut event = Event::new(&mut work, &mut remaining, 65_536, &mut peak);
    let mut log = PackedReasons::new(8, 3, &mut event).unwrap();
    log.assumption(0, 2, &mut event).unwrap();
    log.assumption(1, 7, &mut event).unwrap();
    assert!(log.retained_bytes() <= 65_536);
    assert_eq!(peak, log.retained_bytes());
    log
}

#[test]
fn rule_union_is_complete_sorted_and_unique() {
    let mut log = seeded();
    let mut work = Meter::local(u64::MAX);
    let mut remaining = 100;
    let mut peak = 0;
    let mut event = Event::new(&mut work, &mut remaining, 65_536, &mut peak);
    log.axiom(2, &mut event).unwrap();
    log.rule(3, &[1, 0, 1, 2], &mut event).unwrap();
    assert_eq!(log.cone(3, &mut event).unwrap(), &[2, 7]);
    log.rule(4, &[3, 0], &mut event).unwrap();
    assert_eq!(log.cone(4, &mut event).unwrap(), &[2, 7]);
}

#[test]
fn missing_reason_is_not_an_axiom() {
    let mut log = seeded();
    let mut work = Meter::local(u64::MAX);
    let mut remaining = 100;
    let mut peak = 0;
    let mut event = Event::new(&mut work, &mut remaining, 65_536, &mut peak);
    assert_eq!(
        log.rule(3, &[2], &mut event),
        Err(Refusal::Declined(Decline::MissingReason))
    );
    assert_eq!(log.spans[3], 0);
    assert_eq!(
        log.rule(2, &[2], &mut event),
        Err(Refusal::Declined(Decline::MissingReason))
    );
    log.axiom(2, &mut event).unwrap();
    log.rule(3, &[2], &mut event).unwrap();
    assert_eq!(log.cone(3, &mut event).unwrap(), &[]);
}

#[test]
fn local_prefix_refusal_publishes_no_partial_cone() {
    // Independent tariff: target header1; premise headers2; cursor next2+3;
    // arena copies2; span publication1 =11 actual visits.
    for allowed in 0..11 {
        let mut log = seeded();
        let before = log.literals.len();
        let mut work = Meter::local(u64::MAX);
        let mut remaining = allowed;
        let mut peak = 0;
        let refused = log.rule(
            3,
            &[0, 1],
            &mut Event::new(&mut work, &mut remaining, 65_536, &mut peak),
        );
        assert_eq!(refused, Err(Refusal::Declined(Decline::Work)));
        assert_eq!(work.charged(), allowed);
        assert_eq!(remaining, 0);
        assert_eq!(log.spans[3], 0);
        assert_eq!(log.literals.len(), before);

        let mut work = Meter::local(11);
        let mut remaining = 11;
        log.rule(
            3,
            &[0, 1],
            &mut Event::new(&mut work, &mut remaining, 65_536, &mut peak),
        )
        .unwrap();
        assert_eq!(work.charged(), 11);
        assert_eq!(remaining, 0);
        assert_eq!(&log.literals[log.range::<Stop>(3).unwrap()], &[2, 7]);
    }
}

#[test]
fn global_refusal_preserves_its_type_and_optional_balance() {
    for allowed in 0..11 {
        let mut log = seeded();
        let before = log.literals.len();
        let mut work = Meter::local(allowed);
        let mut remaining = 100;
        let mut peak = 0;
        let refused = log.rule(
            3,
            &[0, 1],
            &mut Event::new(&mut work, &mut remaining, 65_536, &mut peak),
        );
        assert_eq!(
            refused,
            Err(Refusal::Global(Failure::Stopped(Stop::WorkLimit)))
        );
        assert_eq!(work.charged(), allowed);
        assert_eq!(remaining, 100 - allowed);
        assert_eq!(log.spans[3], 0);
        assert_eq!(log.literals.len(), before);
    }
}

#[test]
fn an_overwide_union_keeps_the_target_unpublished() {
    let mut log = seeded();
    let mut work = Meter::local(u64::MAX);
    let mut remaining = 100;
    let mut peak = 0;
    let mut event = Event::new(&mut work, &mut remaining, 65_536, &mut peak);
    log.assumption(2, 9, &mut event).unwrap();
    log.assumption(3, 11, &mut event).unwrap();
    let before = log.literals.len();
    assert_eq!(
        log.rule(4, &[0, 1, 2, 3], &mut event),
        Err(Refusal::Declined(Decline::Width))
    );
    assert_eq!(log.spans[4], 0);
    assert_eq!(log.literals.len(), before);
    log.rule(4, &[0, 1], &mut event).unwrap();
    assert_eq!(log.cone(4, &mut event).unwrap(), &[2, 7]);
}

#[test]
fn an_unadmitted_log_does_no_initialization_work() {
    let mut work = Meter::local(u64::MAX);
    let mut remaining = 100;
    let mut peak = 0;
    let result = PackedReasons::new(
        8,
        3,
        &mut Event::new(&mut work, &mut remaining, 0, &mut peak),
    );
    assert!(matches!(result, Err(Refusal::Declined(Decline::Bytes))));
    assert_eq!(work.charged(), 0);
    assert_eq!(remaining, 100);
    assert_eq!(peak, size_of::<PackedReasons>() as u128);
}

#[derive(Debug, PartialEq, Eq)]
enum Denial {
    Payload(u32),
    Control(Stop),
}

impl zetesis_algebra::Refusal for Denial {
    fn is_resource_refusal(&self) -> bool {
        matches!(self, Self::Payload(_))
    }
    fn from_stop(stop: Stop) -> Self {
        Self::Control(stop)
    }
}

struct Account {
    admitted: u64,
    ceiling: u64,
}
impl Quota for Account {
    type Error = Denial;
    fn reserve(&mut self, _: u64) -> Result<u64, Denial> {
        if self.admitted == self.ceiling {
            return Err(Denial::Payload(41));
        }
        self.admitted += 1;
        Ok(1)
    }
    fn refund(&mut self, unused: u64) {
        self.admitted -= unused;
    }
}

#[test]
fn caller_payload_survives_an_interrupted_publication() {
    let mut log = seeded();
    let before = log.literals.len();
    // Ten visits copy both literals; the final publication visit is refused.
    let mut account = Account {
        admitted: 0,
        ceiling: 10,
    };
    let mut work = Meter::reserved(&mut account);
    let mut remaining = 100;
    let mut peak = 0;
    let result = log.rule(
        3,
        &[0, 1],
        &mut Event::new(&mut work, &mut remaining, 65_536, &mut peak),
    );
    assert_eq!(
        result,
        Err(Refusal::Global(Failure::Refused(Denial::Payload(41))))
    );
    assert_eq!(work.charged(), 10);
    work.refund();
    assert_eq!(remaining, 90);
    assert_eq!(account.admitted, 10);
    assert_eq!(log.spans[3], 0);
    assert_eq!(log.literals.len(), before);
}

struct CancelAccount {
    cancellation: zetesis_algebra::Cancellation,
    admitted: u64,
}
impl Quota for CancelAccount {
    type Error = Denial;
    fn reserve(&mut self, _: u64) -> Result<u64, Denial> {
        if self.admitted == 10 {
            self.cancellation.cancel();
        }
        self.cancellation.poll().map_err(Denial::Control)?;
        self.admitted += 1;
        Ok(1)
    }
    fn refund(&mut self, unused: u64) {
        self.admitted -= unused;
    }
}

#[test]
fn live_cancellation_cannot_publish_a_completed_prefix() {
    let mut log = seeded();
    let before = log.literals.len();
    let mut account = CancelAccount {
        cancellation: zetesis_algebra::Cancellation::default(),
        admitted: 0,
    };
    let mut work = Meter::reserved(&mut account);
    let mut remaining = 100;
    let mut peak = 0;
    let result = log.rule(
        3,
        &[0, 1],
        &mut Event::new(&mut work, &mut remaining, 65_536, &mut peak),
    );
    assert_eq!(
        result,
        Err(Refusal::Global(Failure::Refused(Denial::Control(
            Stop::Cancelled
        ))))
    );
    assert_eq!(work.charged(), 10);
    work.refund();
    assert_eq!(remaining, 90);
    assert_eq!(account.admitted, 10);
    assert_eq!(log.spans[3], 0);
    assert_eq!(log.literals.len(), before);
}

#[test]
fn lazy_existing_reason_skips_antecedent_reads() {
    let mut log = seeded();
    let mut work = Meter::local(1);
    let mut remaining = 1;
    let mut peak = 0;
    log.rule_with(
        0,
        &mut Event::new(&mut work, &mut remaining, 65_536, &mut peak),
        |_, _| -> Result<(), Refusal<Stop>> { panic!("complete reason skips builder") },
    )
    .unwrap();
    assert_eq!(work.charged(), 1);
    assert_eq!(&log.literals[log.range::<Stop>(0).unwrap()], &[2]);
}

#[test]
fn replacing_a_bound_keeps_old_derived_cones_and_failed_prefixes() {
    for allowed in 0..11 {
        let mut log = seeded();
        let mut work = Meter::local(u64::MAX);
        let mut remaining = u64::MAX;
        let mut peak = 0;
        log.rule(
            3,
            &[0],
            &mut Event::new(&mut work, &mut remaining, 65_536, &mut peak),
        )
        .unwrap();
        log.rule(
            4,
            &[3],
            &mut Event::new(&mut work, &mut remaining, 65_536, &mut peak),
        )
        .unwrap();
        let before = log.literals.len();
        let old = log.spans[3];
        let mut work = Meter::local(u64::MAX);
        let mut remaining = allowed;
        let failed = log.replace_with(
            3,
            &mut Event::new(&mut work, &mut remaining, 65_536, &mut peak),
            |builder, event| {
                builder.include(3, event)?;
                builder.include(1, event)
            },
        );
        assert_eq!(failed, Err(Refusal::Declined(Decline::Work)));
        assert_eq!(work.charged(), allowed);
        assert_eq!(log.spans[3], old);
        assert_eq!(log.literals.len(), before);
        let mut work = Meter::local(11);
        let mut remaining = 11;
        log.replace_rule(
            3,
            &[3, 1],
            &mut Event::new(&mut work, &mut remaining, 65_536, &mut peak),
        )
        .unwrap();
        assert_eq!(work.charged(), 11);
        assert_eq!(&log.literals[log.range::<Stop>(3).unwrap()], &[2, 7]);
        assert_eq!(&log.literals[log.range::<Stop>(4).unwrap()], &[2]);
    }
}
