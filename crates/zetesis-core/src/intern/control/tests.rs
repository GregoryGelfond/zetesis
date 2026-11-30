//! Native admission, performed-prefix and retry witnesses.

use super::{Control, ControlledFailure};
use crate::intern::{ContentInterner, Handle, Words, Work};
use std::num::NonZeroUsize;
use zetesis_algebra::{Cancellation, Failure, Meter, Stop, threads::Pool};

struct Permit {
    remaining: u64,
    charged: u64,
    polls: usize,
    stop_poll: Option<usize>,
}
impl Permit {
    fn new(remaining: u64) -> Self {
        Self {
            remaining,
            charged: 0,
            polls: 0,
            stop_poll: None,
        }
    }
}
impl Control for Permit {
    type Error = Stop;
    fn admit(&mut self) -> Result<(), Stop> {
        if self.remaining == 0 {
            return Err(Stop::WorkLimit);
        }
        self.remaining -= 1;
        self.charged += 1;
        Ok(())
    }
    fn poll(&mut self) -> Result<(), Stop> {
        self.polls += 1;
        if self.stop_poll == Some(self.polls) {
            Err(Stop::Cancelled)
        } else {
            Ok(())
        }
    }
}

fn populated(count: u32) -> (ContentInterner<Words>, Vec<Handle>) {
    let interner = ContentInterner::new(Words);
    let handles = (0..count)
        .rev()
        .map(|n| interner.intern(&[n, n ^ 31], &mut Work::default()).unwrap())
        .collect();
    (interner, handles)
}

#[test]
fn insertion_refusal_keeps_every_open_handle() {
    // One three-word key needs four hash units, two probes and four writes.
    for ceiling in 0..10 {
        let mut interner = ContentInterner::new(Words);
        let mut control = Permit::new(ceiling);
        let mut work = Work::default();
        assert_eq!(
            interner.intern_controlled(&[1, 2, 3], &mut control, &mut work),
            Err(ControlledFailure::Control(Stop::WorkLimit))
        );
        assert_eq!(work.total(), ceiling);
        assert_eq!(control.charged, ceiling);
        assert_eq!(interner.pending_len(), 0);
        let pending = interner.intern(&[1, 2, 3], &mut Work::default()).unwrap();
        let generation = interner.freeze(None, &mut Work::default()).unwrap();
        assert_eq!(interner.content(generation.finalize(pending)), [1, 2, 3]);
    }
}

#[test]
fn refused_collection_retains_the_exact_prefix() {
    let (mut interner, handles) = populated(5);
    let mut control = Permit::new(4);
    let mut work = Work::default();
    assert!(matches!(
        interner.freeze_controlled(&mut control, &mut work),
        Err(ControlledFailure::Control(Stop::WorkLimit))
    ));
    assert_eq!(
        work,
        Work {
            written: 4,
            ..Work::default()
        }
    );
    assert_eq!(control.charged, 4);
    assert_eq!(interner.pending_len(), 5);
    assert_eq!(interner.generations(), 0);
    let retry = interner
        .freeze_controlled(&mut Permit::new(u64::MAX), &mut Work::default())
        .unwrap();
    for (value, handle) in (0..5).rev().zip(handles) {
        assert_eq!(
            interner.content(retry.finalize(handle)),
            [value, value ^ 31]
        );
    }
}

#[test]
fn fresh_freeze_agrees_at_every_actual_pool_size() {
    for count in [1, 17, 257, 1025, 4097] {
        let (mut ordinary, handles) = populated(count);
        let mut expected = Work::default();
        let generation = ordinary.freeze(None, &mut expected).unwrap();
        let ids: Vec<_> = handles
            .into_iter()
            .map(|handle| generation.finalize(handle))
            .collect();
        let mut peak = None;
        for workers in [1, 2, 3, 4, 14] {
            let pool = Pool::new(NonZeroUsize::new(workers).unwrap(), |at| {
                format!("native-control-{at}")
            })
            .unwrap();
            let (mut interner, handles) = populated(count);
            let mut meter = Meter::local(u64::MAX);
            let mut actual = Work::default();
            let generation = interner
                .freeze_metered(Some(&pool), None, &mut meter, &mut actual)
                .unwrap();
            assert_eq!(actual, expected);
            assert_eq!(meter.charged(), actual.total());
            assert_eq!(
                handles
                    .into_iter()
                    .map(|handle| generation.finalize(handle))
                    .collect::<Vec<_>>(),
                ids
            );
            assert_eq!(
                *peak.get_or_insert(interner.storage.peak_bytes()),
                interner.storage.peak_bytes()
            );
        }
    }
}

#[test]
fn copies_observe_control_inside_a_large_span() {
    let input = vec![7_u32; 1025];
    let mut output = vec![0_u32; input.len()];
    let mut control = Permit::new(0);
    control.stop_poll = Some(3);
    assert_eq!(
        super::copy(&mut output, &input, &mut control),
        Err(Stop::Cancelled)
    );
    assert!(output[..512].iter().all(|&word| word == 7));
    assert!(output[512..].iter().all(|&word| word == 0));
    assert_eq!(
        control.charged, 0,
        "control copies introduce no native tariff"
    );
}

#[test]
fn receipt_overflow_refuses_before_debit() {
    let interner = ContentInterner::new(Words);
    let mut work = Work {
        hashed: u64::MAX,
        ..Work::default()
    };
    let mut control = Permit::new(4);
    assert_eq!(
        interner.intern_controlled(&[1], &mut control, &mut work),
        Err(ControlledFailure::Native(crate::intern::Refusal::Exhausted))
    );
    assert_eq!(control.charged, 0);
    assert_eq!(work.hashed, u64::MAX);
}

#[test]
fn preexisting_stop_acquires_no_freeze_storage() {
    let (mut interner, _) = populated(2);
    let token = Cancellation::default();
    token.cancel();
    let before = interner.storage.current_bytes();
    let mut meter = Meter::local(u64::MAX);
    let mut work = Work::default();
    assert!(matches!(
        interner.freeze_metered(None, Some(token.polling()), &mut meter, &mut work),
        Err(ControlledFailure::Control(Failure::Stopped(
            Stop::Cancelled
        )))
    ));
    assert_eq!(work, Work::default());
    assert_eq!(meter.charged(), 0);
    assert_eq!(interner.storage.current_bytes(), before);
    assert_eq!(interner.pending_len(), 2);
}

#[test]
fn every_typed_stop_preserves_old_and_pending_membership() {
    // Exhaust all nonrefundable admission boundaries of a complete reused
    // generation. This inspects retained identities, not merely an error code.
    let build = || {
        let mut interner = ContentInterner::new(Words);
        let first = interner.intern(&[9], &mut Work::default()).unwrap();
        let old = interner
            .freeze(None, &mut Work::default())
            .unwrap()
            .finalize(first);
        let pending = [5, 7].map(|value| interner.intern(&[value], &mut Work::default()).unwrap());
        (interner, old, pending)
    };
    let (mut complete, _, _) = build();
    let mut full = Work::default();
    complete
        .freeze_controlled(&mut Permit::new(u64::MAX), &mut full)
        .unwrap();
    for ceiling in 0..full.total() {
        let (mut interner, old, pending) = build();
        let mut control = Permit::new(ceiling);
        let mut work = Work::default();
        assert!(matches!(
            interner.freeze_controlled(&mut control, &mut work),
            Err(ControlledFailure::Control(Stop::WorkLimit))
        ));
        assert_eq!(work.total(), ceiling);
        assert_eq!(control.charged, ceiling);
        assert_eq!(interner.len(), 1);
        assert_eq!(interner.generations(), 1);
        assert_eq!(interner.lookup(&[9], &mut Work::default()), Some(old));
        assert_eq!(interner.pending_len(), 2);
        for (value, handle) in [5, 7].into_iter().zip(pending) {
            assert_eq!(interner.lookup(&[value], &mut Work::default()), None);
            assert_eq!(
                interner.intern(&[value], &mut Work::default()).unwrap(),
                handle
            );
        }
        let retry = interner
            .freeze_controlled(&mut Permit::new(u64::MAX), &mut Work::default())
            .unwrap();
        for (value, handle) in [5, 7].into_iter().zip(pending) {
            assert_eq!(interner.content(retry.finalize(handle)), [value]);
        }
    }
}

#[test]
fn pooled_stops_retain_all_started_task_comparisons() {
    use std::sync::atomic::{AtomicU64, Ordering};
    for workers in [1, 2, 3, 4, 14] {
        let pool = Pool::new(NonZeroUsize::new(workers).unwrap(), |at| {
            format!("sort-stop-{at}")
        })
        .unwrap();
        let token = Cancellation::default();
        let calls = AtomicU64::new(0);
        let mut input: Vec<_> = (0..4097).rev().collect();
        let mut scratch = input.clone();
        let (result, compared) = crate::intern::sort::parallel(
            &mut input,
            &mut scratch,
            Some(&pool),
            |left, right| {
                calls.fetch_add(1, Ordering::Relaxed);
                token.cancel();
                left.cmp(right)
            },
            &|| token.poll(),
        );
        assert_eq!(result, Err(Stop::Cancelled));
        assert!(compared > 0, "a comparator requested the stop");
        assert_eq!(
            compared,
            calls.load(Ordering::Relaxed),
            "every joined task retains its actual work"
        );
    }
}

#[test]
#[should_panic(expected = "a native copy has equal source and destination spans")]
fn native_copy_rejects_mismatched_spans() {
    let _ = super::copy(&mut [0_u32; 3], &[1_u32; 2], &mut Permit::new(0));
}
