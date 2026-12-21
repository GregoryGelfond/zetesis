//! Cancellation reaches native work before any retrospective debit.

use super::*;
use zetesis_algebra::{Cancellation, Stop};

#[test]
fn native_ordering_stops_before_preparation() {
    let mut owner = AtomRegistry::new();
    insert(&mut owner, &atom(0));
    let token = Cancellation::default();
    let mut admitted = 0;
    let result = owner.commit_controlled_with(
        limits(),
        || {
            token.poll()?;
            admitted += 1;
            if admitted == 2 {
                token.cancel();
            }
            Ok::<_, Stop>(())
        },
        || token.poll(),
    );
    assert!(matches!(result, Err(Failure::Stopped(Stop::Cancelled))));
    // One pending-ID visit plus the ordering entry. No native hash/probe or
    // write can receive an admission after the entry requests cancellation.
    assert_eq!(admitted, 2);
    assert_eq!(owner.committed.len(), 0);
    assert_sequence(&owner, &owner.pending, &[0]);
    owner
        .commit_with(limits(), || Ok::<_, Infallible>(()))
        .unwrap();
    assert_sequence(&owner, &owner.committed, &[0]);
    assert_eq!(owner.pending, [] as [crate::catalog::storage::AtomId; 0]);
}

#[test]
fn typed_native_refusal_retains_its_admitted_prefix() {
    // Stop inside the scalar key's hashing: two source entry units, then
    // hash-length + three words. There is no completed native generation.
    let mut owner = AtomRegistry::new();
    insert(&mut owner, &atom(0));
    let mut admitted = 0;
    let result = owner.commit_controlled_with(
        limits(),
        || {
            if admitted == 6 {
                return Err(Stop::WorkLimit);
            }
            admitted += 1;
            Ok(())
        },
        || Ok(()),
    );
    assert!(matches!(result, Err(Failure::Stopped(Stop::WorkLimit))));
    assert_eq!(admitted, 6);
    assert_eq!(owner.committed.len(), 0);
    assert_sequence(&owner, &owner.pending, &[0]);
    owner
        .commit_with(limits(), || Ok::<_, Infallible>(()))
        .unwrap();
    assert_sequence(&owner, &owner.committed, &[0]);
}

#[test]
fn scalar_native_ordering_has_its_exact_receipt() {
    let mut owner = AtomRegistry::new();
    insert(&mut owner, &atom(0));
    let mut charged = 0;
    owner
        .store
        .order_terms(|| {
            charged += 1;
            Ok::<_, Infallible>(())
        })
        .unwrap();
    // One entry + nine hash units + two probes + nine key/offset writes,
    // then one collected coordinate and two publication identity writes.
    assert_eq!(charged, 1 + 9 + 2 + 9 + 3);
    let before = charged;
    owner
        .store
        .order_terms(|| {
            charged += 1;
            Ok::<_, Infallible>(())
        })
        .unwrap();
    assert_eq!(
        charged, before,
        "already ordered tail performs no native work"
    );
}
