//! Used resets preserve epoch ownership while traversal authenticates marks.

use super::*;
use crate::regions::reason_hooks::{NoLog, Scope};
use crate::regions::reasons::Decline;
use crate::regions::witnesses::Frame;
use crate::regions::{Meter, Narrower, chain_position};
use crate::test_support::{SinglePermits, theory};
use crate::{Node, Theory};
use zetesis_algebra::{Failure, Stop, words::Words};

fn reset<Q: Quota + ?Sized>(
    scratch: &mut Scratch,
    chains: usize,
    remaining: &mut u64,
    work: &mut Meter<'_, Q>,
) -> Result<(), Refusal<Q::Error>> {
    scratch.reset_used(chains, &mut Event::new(work, remaining, 0, &mut 0))
}

fn begin<Q: Quota + ?Sized>(
    scratch: &mut Scratch,
    nodes: usize,
    remaining: &mut u64,
    work: &mut Meter<'_, Q>,
) -> Result<(), Refusal<Q::Error>> {
    scratch.begin_with(
        nodes,
        work,
        &mut Scope {
            remaining,
            byte_limit: 0,
            peak: &mut 0,
        },
    )
}

fn shared_cone() -> (Theory, Narrower, usize, usize) {
    let owner = theory(
        3,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::or_pair([0, 1]),
            Node::or_pair([3, 2]),
            Node::implies(3, 2),
        ],
        vec![4],
    );
    // The extra implication keeps node 3 from being absorbed into node 4.
    let index = Narrower::new(&owner);
    let inner = chain_position(index.chain_of[3].unwrap());
    let outer = chain_position(index.chain_of[4].unwrap());
    (owner, index, inner, outer)
}

#[test]
fn reset_charges_only_pending_work_and_preserves_marks() {
    let mut scratch = Scratch {
        seen: vec![1, 4, 0, 3],
        generation: 4,
        stack: vec![7, 8],
        frames: vec![Frame {
            chain: 0,
            next_child: 1,
        }],
        leaves: vec![1],
        candidates: vec![2, 3],
        dirty: vec![1],
        pending: Words::new(vec![2]),
    };
    let before = scratch.retained_bytes();
    let mut remaining = 6;
    let mut work = Meter::local(6);
    reset(&mut scratch, 2, &mut remaining, &mut work).unwrap();
    assert_eq!(scratch.seen, [1, 4, 0, 3]);
    assert_eq!(scratch.generation, 4);
    assert!(scratch.stack.is_empty() && scratch.frames.is_empty());
    assert!(scratch.leaves.is_empty() && scratch.candidates.is_empty());
    assert_eq!(scratch.dirty, [] as [usize; 0]);
    assert_eq!(&*scratch.pending, &[0]);
    // One truncation for each of the five nonempty queues, then one pending
    // word; entries are plain data, so a queue clears in one operation.
    assert_eq!(work.charged(), 6);
    assert_eq!(remaining, 0);
    assert_eq!(scratch.retained_bytes(), before);
}

#[test]
fn next_marking_ignores_stale_complete_membership() {
    let (_, index, inner, outer) = shared_cone();
    let mut scratch = Scratch::default();
    scratch.prepare_dirty(index.chains.len()).unwrap();
    scratch
        .mark_cone_with(&index, outer, &mut Meter::local(u64::MAX), &mut NoLog)
        .unwrap();
    assert!((0..5).all(|node| scratch.visited(node)));
    let prior_marks = scratch.seen.clone();
    let prior_generation = scratch.generation;
    let capacity = scratch.retained_bytes();
    let mut reset_work = Meter::local(1);
    reset(&mut scratch, index.chains.len(), &mut 1, &mut reset_work).unwrap();
    assert_eq!(scratch.seen, prior_marks);
    assert_eq!(scratch.generation, prior_generation);
    let mut work = Meter::local(8);
    scratch
        .mark_cone_with(
            &index,
            inner,
            &mut work,
            &mut Scope {
                remaining: &mut 8,
                byte_limit: 0,
                peak: &mut 0,
            },
        )
        .unwrap();
    for node in 0..index.parents.len() {
        assert_eq!(scratch.visited(node), [0, 1, 3].contains(&node));
    }
    assert_eq!(scratch.generation, prior_generation + 1);
    // One begin-capacity read, root + 2 leaf visits, 2 edges, frame push/pop.
    assert_eq!(work.charged(), 8);
    assert_eq!(scratch.retained_bytes(), capacity);
}

#[test]
fn incomplete_marking_cannot_hide_nodes_after_reset() {
    let (_, index, _, outer) = shared_cone();
    let mut scratch = Scratch::default();
    scratch.prepare_dirty(index.chains.len()).unwrap();
    scratch
        .mark_cone_with(&index, outer, &mut Meter::local(u64::MAX), &mut NoLog)
        .unwrap();
    let mut work = Meter::local(3);
    let mut remaining = 3;
    assert!(matches!(
        scratch.mark_cone_with(
            &index,
            outer,
            &mut work,
            &mut Scope {
                remaining: &mut remaining,
                byte_limit: 0,
                peak: &mut 0
            }
        ),
        Err(Refusal::Declined(Decline::Work))
    ));
    assert_eq!(work.charged(), 3);
    assert!(scratch.visited(4));
    assert!(!scratch.visited(3));
    let generation = scratch.generation;
    // One unfinished root frame and the pending word remain; marks survive.
    let mut reset_work = Meter::local(2);
    reset(&mut scratch, index.chains.len(), &mut 2, &mut reset_work).unwrap();
    assert_eq!(scratch.generation, generation);
    assert_eq!(reset_work.charged(), 2);
    let mut work = Meter::local(u64::MAX);
    let mut remaining = u64::MAX;
    scratch
        .mark_cone_with(
            &index,
            outer,
            &mut work,
            &mut Scope {
                remaining: &mut remaining,
                byte_limit: 0,
                peak: &mut 0,
            },
        )
        .unwrap();
    for node in 0..index.parents.len() {
        assert_eq!(scratch.visited(node), node < 5);
    }
    assert_eq!(scratch.generation, generation + 1);
}

fn wrapping() -> Scratch {
    Scratch {
        seen: vec![1, u32::MAX, 0, u32::MAX],
        generation: u32::MAX,
        ..Scratch::default()
    }
}

#[test]
fn interrupted_wrap_keeps_its_generation_until_all_marks_clear() {
    for allowed in 0_u64..5 {
        let mut scratch = wrapping();
        // A reset with no pending work does not force the rollover early.
        reset(&mut scratch, 0, &mut 0, &mut Meter::local(0)).unwrap();
        let mut remaining = allowed;
        let mut work = Meter::local(5);
        assert!(matches!(
            begin(&mut scratch, 4, &mut remaining, &mut work),
            Err(Refusal::Declined(Decline::Work))
        ));
        assert_eq!(work.charged(), allowed);
        assert_eq!(scratch.generation, u32::MAX);
        let cleared = usize::try_from(allowed.saturating_sub(1)).unwrap();
        let mut expected = [1, u32::MAX, 0, u32::MAX];
        expected[..cleared].fill(0);
        assert_eq!(scratch.seen, expected);
        reset(&mut scratch, 0, &mut 0, &mut Meter::local(0)).unwrap();
        assert_eq!(scratch.seen, expected);
        assert_eq!(scratch.generation, u32::MAX);
        let mut retry = Meter::local(5);
        begin(&mut scratch, 4, &mut 5, &mut retry).unwrap();
        assert_eq!(retry.charged(), 5);
        assert_eq!(scratch.generation, 1);
        assert_eq!(scratch.seen, [0; 4]);
        assert!((0..4).all(|node| !scratch.visited(node)));
    }
}

#[test]
fn cancellation_during_wrap_keeps_the_admitted_prefix() {
    for allowed in 0..5 {
        let mut scratch = wrapping();
        let mut quota = SinglePermits::new(allowed, Stop::Cancelled);
        let mut work = Meter::reserved(&mut quota);
        let mut remaining = 5;
        assert!(matches!(
            begin(&mut scratch, 4, &mut remaining, &mut work),
            Err(Refusal::Global(Failure::Refused(Stop::Cancelled)))
        ));
        assert_eq!(work.charged(), allowed);
        assert_eq!(remaining, 5 - allowed);
        assert_eq!(scratch.generation, u32::MAX);
        reset(&mut scratch, 0, &mut 0, &mut Meter::local(0)).unwrap();
        begin(&mut scratch, 4, &mut 5, &mut Meter::local(5)).unwrap();
        assert_eq!(scratch.generation, 1);
        assert!((0..4).all(|node| !scratch.visited(node)));
    }
}

#[test]
fn partially_extended_marks_retry_without_reusing_old_membership() {
    let mut scratch = Scratch {
        seen: Vec::with_capacity(4),
        generation: 1,
        ..Scratch::default()
    };
    scratch.seen.push(1);
    let mut work = Meter::local(4);
    assert!(matches!(
        begin(&mut scratch, 4, &mut 2, &mut work),
        Err(Refusal::Declined(Decline::Work))
    ));
    assert_eq!(scratch.seen, [1, 0]);
    assert_eq!(scratch.generation, 1);
    assert_eq!(work.charged(), 2);
    reset(&mut scratch, 0, &mut 0, &mut Meter::local(0)).unwrap();
    assert_eq!(scratch.seen, [1, 0]);
    let mut retry = Meter::local(3);
    begin(&mut scratch, 4, &mut 3, &mut retry).unwrap();
    assert_eq!(retry.charged(), 3);
    assert_eq!(scratch.generation, 2);
    assert!((0..4).all(|node| !scratch.visited(node)));
}
