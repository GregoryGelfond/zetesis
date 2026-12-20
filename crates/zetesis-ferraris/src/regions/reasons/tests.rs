use std::collections::BTreeSet;

use proptest::prelude::*;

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

/// Every fact's published cone read through the directory, or `None`.
fn represented(log: &PackedReasons) -> Vec<Option<Vec<u32>>> {
    (0..log.facts)
        .map(|fact| {
            log.span(fact)
                .unwrap()
                .map(|range| log.arena[range].to_vec())
        })
        .collect()
}

/// An empty log with ample work and bytes, over `facts` facts.
fn empty(facts: usize, width: usize) -> PackedReasons {
    let mut work = Meter::local(u64::MAX);
    let mut remaining = u64::MAX;
    let mut peak = 0;
    PackedReasons::new(
        facts,
        width,
        &mut Event::new(&mut work, &mut remaining, 1 << 20, &mut peak),
    )
    .unwrap()
}

fn unlimited<Q: Quota + ?Sized>(
    log: &mut PackedReasons,
    work: &mut Meter<'_, Q>,
    publish: impl FnOnce(&mut PackedReasons, &mut Event<'_, '_, Q>) -> Result<(), Refusal<Q::Error>>,
) -> Result<(), Refusal<Q::Error>> {
    let mut remaining = u64::MAX;
    let mut peak = 0;
    publish(
        log,
        &mut Event::new(work, &mut remaining, 1 << 20, &mut peak),
    )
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
        Err(Refusal::Unexplained(Unexplained::MissingReason))
    );
    assert_eq!(log.span(3), Ok(None));
    assert_eq!(
        log.rule(2, &[2], &mut event),
        Err(Refusal::Unexplained(Unexplained::MissingReason))
    );
    log.axiom(2, &mut event).unwrap();
    log.rule(3, &[2], &mut event).unwrap();
    assert_eq!(log.cone(3, &mut event).unwrap(), &[]);
}

#[test]
fn a_fact_on_an_untaken_page_is_missing() {
    let mut log = empty(130, 2);
    let mut work = Meter::local(u64::MAX);
    unlimited(&mut log, &mut work, |log, event| log.axiom(0, event)).unwrap();
    assert_eq!(log.directory, [log.directory[0], None, None]);
    assert_eq!(
        unlimited(&mut log, &mut work, |log, event| log.rule(1, &[70], event)),
        Err(Refusal::Unexplained(Unexplained::MissingReason))
    );
    assert_eq!(log.span(70), Ok(None));
    assert_eq!(log.span(1), Ok(None));
}

#[test]
fn local_prefix_refusal_publishes_no_partial_cone() {
    // Independent tariff: target header1; premise headers2; cursor next2+3;
    // arena copies2; span publication1 =11 actual visits. Fact 3 shares the
    // page the seeds already took, so no page is zeroed.
    for allowed in 0..11 {
        let mut log = seeded();
        let before = log.arena.len();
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
        assert_eq!(log.span(3), Ok(None));
        assert_eq!(log.arena.len(), before);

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
        assert_eq!(&log.arena[log.range::<Stop>(3).unwrap()], &[2, 7]);
    }
}

#[test]
fn global_refusal_preserves_its_type_and_optional_balance() {
    for allowed in 0..11 {
        let mut log = seeded();
        let before = log.arena.len();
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
        assert_eq!(log.span(3), Ok(None));
        assert_eq!(log.arena.len(), before);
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
    let before = log.arena.len();
    assert_eq!(
        log.rule(4, &[0, 1, 2, 3], &mut event),
        Err(Refusal::Unexplained(Unexplained::Width))
    );
    assert_eq!(log.span(4), Ok(None));
    assert_eq!(log.arena.len(), before);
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

#[test]
fn construction_visits_each_directory_entry_once() {
    // Four reservations (directory, two union buffers, arena), then one zero
    // per page of 64 facts: no span is visited until its page is taken.
    for (facts, pages) in [(1, 1_usize), (63, 1), (64, 1), (65, 2), (128, 2), (129, 3)] {
        let mut work = Meter::local(u64::MAX);
        let mut remaining = u64::MAX;
        let mut peak = 0;
        let log = PackedReasons::new(
            facts,
            3,
            &mut Event::new(&mut work, &mut remaining, 1 << 20, &mut peak),
        )
        .unwrap();
        assert_eq!(work.charged(), 4 + u64::try_from(pages).unwrap());
        assert_eq!(log.directory.len(), pages);
        assert!(log.directory.iter().all(Option::is_none));
        assert_eq!(log.arena, [] as [u32; 0]);
        assert_eq!(peak, log.retained_bytes());
    }
}

#[test]
fn every_construction_refusal_prefix_has_its_exact_debit() {
    // 129 facts: four reservations and three directory zeros = 7 visits.
    for allowed in 0..7 {
        let mut work = Meter::local(u64::MAX);
        let mut remaining = allowed;
        let mut peak = 0;
        let local = PackedReasons::new(
            129,
            2,
            &mut Event::new(&mut work, &mut remaining, 1 << 20, &mut peak),
        );
        assert!(matches!(local, Err(Refusal::Declined(Decline::Work))));
        assert_eq!((work.charged(), remaining), (allowed, 0));
        let mut work = Meter::local(allowed);
        let mut remaining = 100;
        let global = PackedReasons::new(
            129,
            2,
            &mut Event::new(&mut work, &mut remaining, 1 << 20, &mut peak),
        );
        assert!(matches!(
            global,
            Err(Refusal::Global(Failure::Stopped(Stop::WorkLimit)))
        ));
        assert_eq!((work.charged(), remaining), (allowed, 100 - allowed));
    }
}

#[test]
fn an_ample_arena_holds_every_page_and_full_width_cone() {
    let log = empty(130, 2);
    assert!(log.arena.capacity() >= 3 * PAGE_WORDS + 130 * 2);
}

#[test]
fn a_tight_arena_takes_only_what_other_owners_leave() {
    let (facts, width) = (130, 2);
    // The header, three directory words and two union buffers, then exactly
    // 200 arena words: fewer than the 644 an ample arena would request.
    let limit = size_of::<PackedReasons>() as u128 + 4 * 3 + 2 * 2 * 4 + 200 * 4;
    let mut work = Meter::local(u64::MAX);
    let mut remaining = u64::MAX;
    let mut peak = 0;
    let log = PackedReasons::new(
        facts,
        width,
        &mut Event::new(&mut work, &mut remaining, limit, &mut peak),
    )
    .unwrap();
    assert!(log.arena.capacity() >= 200);
    assert!(log.retained_bytes() <= limit);
    assert_eq!(peak, log.retained_bytes());
}

#[test]
fn an_absent_page_is_one_directory_word() {
    assert_eq!(size_of::<Option<Page>>(), size_of::<u32>());
}

#[test]
fn absence_reserves_no_page_offset() {
    // Offsets are stored plus one, so zero to the last word below u32::MAX
    // all round-trip and only an offset past that is refused.
    assert_eq!(Page::at(0).unwrap().offset(), Ok(0));
    let last = usize::try_from(u32::MAX - 1).unwrap();
    assert_eq!(Page::at(last).unwrap().offset(), Ok(last));
    assert_eq!(Page::at(last + 1), Err(Stop::StorageLimit));
}

#[test]
fn first_publication_on_a_page_zeroes_its_sixty_four_spans() {
    let mut log = empty(130, 2);
    // Assumption on an untaken page: existing1, literal staging1, page
    // zeroes64, literal copy1, publication1 = 68.
    let mut work = Meter::local(u64::MAX);
    unlimited(&mut log, &mut work, |log, event| {
        log.assumption(70, 5, event)
    })
    .unwrap();
    assert_eq!(work.charged(), 68);
    // The same page again: 1 + 1 + 1 + 1 = 4.
    let mut work = Meter::local(u64::MAX);
    unlimited(&mut log, &mut work, |log, event| {
        log.assumption(71, 6, event)
    })
    .unwrap();
    assert_eq!(work.charged(), 4);
    // An axiom on another untaken page: existing1, zeroes64, publication1.
    let mut work = Meter::local(u64::MAX);
    unlimited(&mut log, &mut work, |log, event| log.axiom(0, event)).unwrap();
    assert_eq!(work.charged(), 66);
    // Page 1, its two cones, then page 0.
    assert_eq!(log.arena.len(), PAGE_WORDS + 2 + PAGE_WORDS);
    let mut expected = vec![None; 130];
    expected[70] = Some(vec![5]);
    expected[71] = Some(vec![6]);
    expected[0] = Some(vec![]);
    assert_eq!(represented(&log), expected);
}

#[test]
fn clustered_facts_share_one_page() {
    let mut log = empty(256, 2);
    let mut work = Meter::local(u64::MAX);
    for fact in 0..8 {
        unlimited(&mut log, &mut work, |log, event| log.axiom(fact, event)).unwrap();
    }
    // One page: 66 for the first axiom, then existing1 + publication1 each.
    assert_eq!(work.charged(), 66 + 7 * 2);
    assert_eq!(log.arena.len(), PAGE_WORDS);
    assert_eq!(log.directory.iter().flatten().count(), 1);
}

#[test]
fn dispersed_facts_take_one_page_each() {
    let mut log = empty(256, 2);
    let mut work = Meter::local(u64::MAX);
    for fact in [0, 64, 128, 192, 255] {
        unlimited(&mut log, &mut work, |log, event| log.axiom(fact, event)).unwrap();
    }
    // Four pages at 66 visits; 255 shares the last page: 2.
    assert_eq!(work.charged(), 4 * 66 + 2);
    assert_eq!(log.arena.len(), 4 * PAGE_WORDS);
    assert_eq!(log.directory.iter().flatten().count(), 4);
}

#[test]
fn neighbouring_facts_across_a_page_edge_keep_their_own_spans() {
    let mut log = empty(65, 2);
    let mut work = Meter::local(u64::MAX);
    unlimited(&mut log, &mut work, |log, event| {
        log.assumption(63, 1, event)
    })
    .unwrap();
    unlimited(&mut log, &mut work, |log, event| {
        log.assumption(64, 2, event)
    })
    .unwrap();
    assert_eq!(work.charged(), 2 * 68);
    let page = |index: usize| log.directory[index].unwrap().offset().unwrap();
    assert_eq!(log.slot(63), Ok(Some(page(0) + 2 * 63)));
    assert_eq!(log.slot(64), Ok(Some(page(1))));
    let mut expected = vec![None; 65];
    expected[63] = Some(vec![1]);
    expected[64] = Some(vec![2]);
    assert_eq!(represented(&log), expected);
}

#[test]
fn a_fact_past_the_last_is_invalid_inside_its_page() {
    for facts in [64, 65] {
        let mut log = empty(facts, 2);
        let mut work = Meter::local(u64::MAX);
        assert_eq!(
            unlimited(&mut log, &mut work, |log, event| log.axiom(facts, event)),
            Err(Refusal::Global(Failure::Stopped(Stop::InvalidProgram)))
        );
        // Only the existing-reason read ran.
        assert_eq!(work.charged(), 1);
        assert_eq!(log.arena, [] as [u32; 0]);
    }
}

/// Fill the arena with words no span names, as replaced cones leave them, so
/// that exactly `free` words of its fixed capacity remain.
fn leave_free(log: &mut PackedReasons, free: usize) {
    let length = log.arena.capacity() - free;
    assert!(length >= log.arena.len());
    log.arena.resize(length, u32::MAX);
}

#[test]
fn a_page_and_cone_that_fit_exactly_publish() {
    let mut log = empty(130, 2);
    leave_free(&mut log, PAGE_WORDS + 1);
    let mut work = Meter::local(u64::MAX);
    unlimited(&mut log, &mut work, |log, event| {
        log.assumption(70, 5, event)
    })
    .unwrap();
    assert_eq!(log.arena.len(), log.arena.capacity());
    assert_eq!(represented(&log)[70], Some(vec![5]));
}

#[test]
fn a_page_that_does_not_fit_declines_before_its_first_word() {
    let mut log = empty(130, 2);
    leave_free(&mut log, PAGE_WORDS);
    let (before, directory) = (log.arena.clone(), log.directory.clone());
    let mut work = Meter::local(u64::MAX);
    assert_eq!(
        unlimited(&mut log, &mut work, |log, event| log
            .assumption(70, 5, event)),
        Err(Refusal::Declined(Decline::Bytes))
    );
    // Existing-reason read and literal staging only; capacity is checked
    // before the page's first zero.
    assert_eq!(work.charged(), 2);
    assert_eq!(
        (log.arena.clone(), log.directory.clone()),
        (before, directory)
    );
    assert!(represented(&log).iter().all(Option::is_none));
}

#[test]
fn a_cone_that_does_not_fit_on_a_taken_page_declines_unwritten() {
    let mut log = empty(130, 2);
    let mut work = Meter::local(u64::MAX);
    unlimited(&mut log, &mut work, |log, event| {
        log.assumption(70, 5, event)
    })
    .unwrap();
    leave_free(&mut log, 0);
    let (before, directory) = (log.arena.clone(), log.directory.clone());
    let mut work = Meter::local(u64::MAX);
    assert_eq!(
        unlimited(&mut log, &mut work, |log, event| log
            .assumption(71, 6, event)),
        Err(Refusal::Declined(Decline::Bytes))
    );
    assert_eq!(work.charged(), 2);
    assert_eq!(
        (log.arena.clone(), log.directory.clone()),
        (before, directory)
    );
}

#[test]
fn an_axiom_still_publishes_on_a_full_taken_page() {
    // An axiom's empty cone needs no arena word once its page is taken.
    let mut log = empty(130, 2);
    let mut work = Meter::local(u64::MAX);
    unlimited(&mut log, &mut work, |log, event| {
        log.assumption(70, 5, event)
    })
    .unwrap();
    leave_free(&mut log, 0);
    unlimited(&mut log, &mut work, |log, event| log.axiom(72, event)).unwrap();
    assert_eq!(represented(&log)[72], Some(vec![]));
}

#[test]
fn every_new_page_refusal_prefix_keeps_the_log_unchanged() {
    // Fact 70 is on an untaken page: 68 visits, as derived above.
    let prepared = || {
        let mut log = empty(130, 2);
        let mut work = Meter::local(u64::MAX);
        unlimited(&mut log, &mut work, |log, event| log.axiom(0, event)).unwrap();
        log
    };
    for allowed in 0..68 {
        for local in [true, false] {
            let mut log = prepared();
            let (arena, directory, cones) =
                (log.arena.clone(), log.directory.clone(), represented(&log));
            let mut work = Meter::local(if local { u64::MAX } else { allowed });
            let initial = if local { allowed } else { 100 };
            let mut remaining = initial;
            let mut peak = 0;
            let refused = log.assumption(
                70,
                5,
                &mut Event::new(&mut work, &mut remaining, 1 << 20, &mut peak),
            );
            let expected = if local {
                Refusal::Declined(Decline::Work)
            } else {
                Refusal::Global(Failure::Stopped(Stop::WorkLimit))
            };
            assert_eq!(refused, Err(expected));
            assert_eq!((work.charged(), remaining), (allowed, initial - allowed));
            assert_eq!(log.arena, arena);
            assert_eq!(log.directory, directory);
            assert_eq!(represented(&log), cones);
            let mut work = Meter::local(68);
            let mut remaining = 68;
            log.assumption(
                70,
                5,
                &mut Event::new(&mut work, &mut remaining, 1 << 20, &mut peak),
            )
            .unwrap();
            assert_eq!(remaining, 0);
            assert_eq!(represented(&log)[70], Some(vec![5]));
        }
    }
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
    let before = log.arena.len();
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
    assert_eq!(log.span(3), Ok(None));
    assert_eq!(log.arena.len(), before);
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
    let before = log.arena.len();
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
    assert_eq!(log.span(3), Ok(None));
    assert_eq!(log.arena.len(), before);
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
    assert_eq!(&log.arena[log.range::<Stop>(0).unwrap()], &[2]);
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
        let before = log.arena.len();
        let old = log.span(3).unwrap();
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
        assert_eq!(log.span(3).unwrap(), old);
        assert_eq!(log.arena.len(), before);
        let mut work = Meter::local(11);
        let mut remaining = 11;
        log.replace_rule(
            3,
            &[3, 1],
            &mut Event::new(&mut work, &mut remaining, 65_536, &mut peak),
        )
        .unwrap();
        assert_eq!(work.charged(), 11);
        assert_eq!(&log.arena[log.range::<Stop>(3).unwrap()], &[2, 7]);
        assert_eq!(&log.arena[log.range::<Stop>(4).unwrap()], &[2]);
    }
}

/// One publication request, as the closure hooks issue them.
#[derive(Clone, Debug)]
enum Request {
    Assumption { fact: usize, literal: u32 },
    Axiom { fact: usize },
    Rule { fact: usize, premises: Vec<usize> },
    Replace { fact: usize, premises: Vec<usize> },
}

/// The dense reading the pages represent: one optional cone per fact, plus
/// the arena words each successful publication appends and the pages taken.
struct Dense {
    cones: Vec<Option<BTreeSet<u32>>>,
    pages: BTreeSet<usize>,
    used: usize,
    capacity: usize,
    width: usize,
}

impl Dense {
    fn union(&self, premises: &[usize]) -> Result<BTreeSet<u32>, Refusal<Stop>> {
        let mut union = BTreeSet::new();
        for &premise in premises {
            let cone = self.cones[premise]
                .as_ref()
                .ok_or(Refusal::Unexplained(Unexplained::MissingReason))?;
            union.extend(cone);
            if union.len() > self.width {
                return Err(Refusal::Unexplained(Unexplained::Width));
            }
        }
        Ok(union)
    }

    fn publish(&mut self, fact: usize, cone: BTreeSet<u32>) -> Result<(), Refusal<Stop>> {
        let page = fact / PAGE_SPANS;
        let needed = cone.len()
            + if self.pages.contains(&page) {
                0
            } else {
                PAGE_WORDS
            };
        if self.used + needed > self.capacity {
            return Err(Refusal::Declined(Decline::Bytes));
        }
        self.used += needed;
        self.pages.insert(page);
        self.cones[fact] = Some(cone);
        Ok(())
    }

    fn apply(&mut self, request: &Request) -> Result<(), Refusal<Stop>> {
        match request {
            Request::Assumption { fact, literal } => {
                if self.cones[*fact].is_some() {
                    Ok(())
                } else if self.width == 0 {
                    Err(Refusal::Unexplained(Unexplained::Width))
                } else {
                    self.publish(*fact, BTreeSet::from([*literal]))
                }
            }
            Request::Axiom { fact } => {
                if self.cones[*fact].is_some() {
                    Ok(())
                } else {
                    self.publish(*fact, BTreeSet::new())
                }
            }
            Request::Rule { fact, premises } => {
                if self.cones[*fact].is_some() {
                    Ok(())
                } else {
                    let union = self.union(premises)?;
                    self.publish(*fact, union)
                }
            }
            Request::Replace { fact, premises } => match self.union(premises) {
                Ok(union) => self.publish(*fact, union),
                // An unexplainable tighter bound makes the slot unexplained.
                Err(unexplained @ Refusal::Unexplained(_)) => {
                    self.cones[*fact] = None;
                    Err(unexplained)
                }
                Err(refusal) => Err(refusal),
            },
        }
    }
}

fn issue(log: &mut PackedReasons, request: &Request) -> Result<(), Refusal<Stop>> {
    let mut work = Meter::local(u64::MAX);
    let result = unlimited(log, &mut work, |log, event| match request {
        Request::Assumption { fact, literal } => log.assumption(*fact, *literal, event),
        Request::Axiom { fact } => log.axiom(*fact, event),
        Request::Rule { fact, premises } => log.rule(*fact, premises, event),
        Request::Replace { fact, premises } => log.replace_rule(*fact, premises, event),
    });
    result.map_err(|refusal| match refusal {
        Refusal::Global(failure) => panic!("an ample event has no global failure: {failure:?}"),
        refusal => refusal,
    })
}

/// Facts near both edges of each page and the universe, so that requests
/// cluster on one page or disperse across several.
fn requests(facts: usize) -> impl Strategy<Value = Vec<Request>> {
    let edges: BTreeSet<usize> = [0, 1, 2, 31, 62, 63, 64, 65, 66, 126, 127, 128, 129, 150]
        .into_iter()
        .chain([facts - 1, facts.saturating_sub(2)])
        .filter(|&fact| fact < facts)
        .collect();
    let fact = prop::sample::select(edges.into_iter().collect::<Vec<_>>());
    let premises = prop::collection::vec(fact.clone(), 0..4);
    let request = prop_oneof![
        (fact.clone(), 0_u32..24).prop_map(|(fact, literal)| Request::Assumption { fact, literal }),
        fact.clone().prop_map(|fact| Request::Axiom { fact }),
        (fact.clone(), premises.clone())
            .prop_map(|(fact, premises)| Request::Rule { fact, premises }),
        (fact, premises).prop_map(|(fact, premises)| Request::Replace { fact, premises }),
    ];
    prop::collection::vec(request, 1..48)
}

fn scenarios() -> impl Strategy<Value = (usize, usize, usize, Vec<Request>)> {
    (
        prop::sample::select(vec![1_usize, 2, 63, 64, 65, 127, 128, 129, 200]),
        0_usize..4,
        0_usize..1024,
    )
        .prop_flat_map(|(facts, width, words)| {
            (Just(facts), Just(width), Just(words), requests(facts))
        })
}

proptest! {
    #[test]
    fn paged_cones_equal_the_dense_reading((facts, width, words, requests) in scenarios()) {
        // The limit leaves about `words` arena words after the header, the
        // directory and the union buffers; the dense reading uses whatever
        // capacity the arena actually received.
        let limit = size_of::<PackedReasons>() as u128
            + 4 * facts.div_ceil(PAGE_SPANS) as u128
            + 8 * width as u128
            + 4 * words as u128;
        let mut work = Meter::local(u64::MAX);
        let mut remaining = u64::MAX;
        let mut peak = 0;
        let mut log = PackedReasons::new(
            facts,
            width,
            &mut Event::new(&mut work, &mut remaining, limit, &mut peak),
        )
        .unwrap();
        let mut dense = Dense {
            cones: vec![None; facts],
            pages: BTreeSet::new(),
            used: 0,
            capacity: log.arena.capacity(),
            width,
        };
        for request in &requests {
            prop_assert_eq!(issue(&mut log, request), dense.apply(request), "{:?}", request);
            let expected: Vec<Option<Vec<u32>>> = dense
                .cones
                .iter()
                .map(|cone| cone.as_ref().map(|cone| cone.iter().copied().collect()))
                .collect();
            prop_assert_eq!(represented(&log), expected);
            prop_assert_eq!(log.arena.len(), dense.used);
            let taken: BTreeSet<usize> = log
                .directory
                .iter()
                .enumerate()
                .filter_map(|(page, entry)| entry.map(|_| page))
                .collect();
            prop_assert_eq!(&taken, &dense.pages);
        }
    }
}

#[test]
fn an_unexplainable_replacement_forgets_the_older_cone() {
    // Fact 3 holds a complete cone; its tighter replacement needs fact 5,
    // which has none. The old cone justified only the weaker bound.
    let mut log = seeded();
    let mut work = Meter::local(u64::MAX);
    unlimited(&mut log, &mut work, |log, event| log.rule(3, &[0], event)).unwrap();
    unlimited(&mut log, &mut work, |log, event| log.rule(4, &[3], event)).unwrap();
    let before = (log.span(0).unwrap(), log.span(4).unwrap(), log.arena.len());
    let mut work = Meter::local(u64::MAX);
    let result = unlimited(&mut log, &mut work, |log, event| {
        log.replace_rule(3, &[3, 5], event)
    });
    assert_eq!(
        result,
        Err(Refusal::Unexplained(Unexplained::MissingReason))
    );
    assert_eq!(log.span(3).unwrap(), None);
    assert_eq!(
        (log.span(0).unwrap(), log.span(4).unwrap(), log.arena.len()),
        before
    );
}

#[test]
fn an_over_width_replacement_forgets_the_older_cone() {
    let mut log = seeded();
    let mut work = Meter::local(u64::MAX);
    unlimited(&mut log, &mut work, |log, event| {
        log.assumption(2, 9, event)
    })
    .unwrap();
    unlimited(&mut log, &mut work, |log, event| log.rule(3, &[0], event)).unwrap();
    unlimited(&mut log, &mut work, |log, event| {
        log.assumption(6, 11, event)
    })
    .unwrap();
    // Four distinct literals exceed the width of three.
    let result = unlimited(&mut log, &mut work, |log, event| {
        log.replace_rule(3, &[0, 1, 2, 6], event)
    });
    assert_eq!(result, Err(Refusal::Unexplained(Unexplained::Width)));
    assert_eq!(log.span(3).unwrap(), None);
}

#[test]
fn forgetting_costs_one_visit_after_the_failed_union() {
    let mut log = seeded();
    let mut work = Meter::local(u64::MAX);
    unlimited(&mut log, &mut work, |log, event| log.rule(3, &[0], event)).unwrap();
    // A failed replacement of a published fact: one lookup visit, one visit
    // per included premise (its missing range ends the first union), then
    // one visit for the forgetting write.
    let mut work = Meter::local(u64::MAX);
    let mut remaining = 3;
    let mut peak = 0;
    let result = log.replace_rule(
        3,
        &[5],
        &mut Event::new(&mut work, &mut remaining, 65_536, &mut peak),
    );
    assert_eq!(
        result,
        Err(Refusal::Unexplained(Unexplained::MissingReason))
    );
    assert_eq!((work.charged(), remaining), (3, 0));
    assert_eq!(log.span(3).unwrap(), None);
}

/// Replace fact 3's published cone with one resting on the unexplained fact
/// 5, with allowance for the lookup and the premise but not the forgetting.
fn refused_forgetting() -> (
    Result<(), Refusal<Stop>>,
    PackedReasons,
    Option<Range<usize>>,
) {
    let mut log = seeded();
    let mut work = Meter::local(u64::MAX);
    unlimited(&mut log, &mut work, |log, event| log.rule(3, &[0], event)).unwrap();
    let old = log.span(3).unwrap();
    let mut work = Meter::local(u64::MAX);
    let mut remaining = 2;
    let mut peak = 0;
    let result = log.replace_rule(
        3,
        &[5],
        &mut Event::new(&mut work, &mut remaining, 65_536, &mut peak),
    );
    (result, log, old)
}

#[test]
fn a_refused_forgetting_visit_is_a_work_refusal() {
    // A work refusal ends the replay (`logged_replay_still_ends_on_exhausted_work`),
    // so no later read sees the cone this replacement could not forget.
    let (result, _, _) = refused_forgetting();
    assert_eq!(result, Err(Refusal::Declined(Decline::Work)));
}

#[test]
fn a_refused_forgetting_visit_keeps_the_old_cone() {
    let (_, log, old) = refused_forgetting();
    assert_eq!(log.span(3).unwrap(), old);
}
