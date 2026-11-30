//! Real source quotas retain work before typed sort-admission failure.

use super::*;
use crate::test_support::location;
use std::num::NonZeroUsize;
use zetesis_core::intern::Words;

#[test]
fn a_refused_sort_retains_the_source_prefix() {
    for workers in [1, 2, 3, 4, 14] {
        let pool = Pool::new(NonZeroUsize::new(workers).unwrap(), |n| {
            format!("source-native-{n}")
        })
        .unwrap();
        let mut interner = ContentInterner::new(Words);
        let handles: Vec<_> = (0..17)
            .rev()
            .map(|word| interner.intern(&[word], &mut Work::default()).unwrap())
            .collect();
        let mut counters = Counters::default();
        // Seventeen collection writes, followed by a 102-comparison admitted
        // ceiling. Exactly one unit is missing from that complete reservation.
        let limits = crate::FormulaLimits {
            max_work: 118,
            ..crate::FormulaLimits::default()
        };
        let mut actual = Work::default();
        let result = freeze(
            &mut interner,
            Some(&pool),
            GroundingWork::new(&limits, &mut counters, location()),
            &mut actual,
            |_| panic!("fixture has sufficient native storage"),
        );
        assert!(matches!(
            result,
            Err(FormulaFailure::Limit {
                resource: crate::FormulaResource::Work,
                observed: 119,
                limit: 118,
                ..
            })
        ));
        assert_eq!(
            actual,
            Work {
                written: 17,
                ..Work::default()
            }
        );
        assert_eq!(counters.accounting.work, 17);
        assert_eq!(interner.pending_len(), 17);
        assert_eq!(interner.len(), 0);
        let before = counters.accounting.work;
        let mut retry_work = Work::default();
        let retry = freeze(
            &mut interner,
            Some(&pool),
            GroundingWork::new(&crate::FormulaLimits::default(), &mut counters, location()),
            &mut retry_work,
            |_| panic!("retry has sufficient native storage"),
        )
        .unwrap();
        assert_eq!(counters.accounting.work, before + retry_work.total());
        for (word, handle) in (0..17).rev().zip(handles) {
            assert_eq!(interner.content(retry.finalize(handle)), [word]);
        }
    }
}

#[test]
fn unused_grants_are_not_a_source_charge() {
    let mut interner = ContentInterner::new(Words);
    interner.intern(&[7], &mut Work::default()).unwrap();
    let mut counters = Counters::default();
    let limits = crate::FormulaLimits::default();
    let mut work = Work::default();
    let generation = freeze(
        &mut interner,
        None,
        GroundingWork::new(&limits, &mut counters, location()),
        &mut work,
        |_| panic!("singleton has sufficient native storage"),
    )
    .unwrap();
    assert_eq!(generation.base(), 0);
    assert_eq!(
        work,
        Work {
            written: 3,
            ..Work::default()
        }
    );
    assert_eq!(
        counters.accounting.work, 3,
        "the first 256-unit grant is not spent work"
    );
}
