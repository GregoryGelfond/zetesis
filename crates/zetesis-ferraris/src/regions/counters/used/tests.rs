//! First-touch tags represent the eager zero reset of every neutral count.

use proptest::prelude::*;

use super::*;

/// Logical count of a chain: its cell under a published tag, zero otherwise.
fn logical<C: Count>(counts: &Counters<C>, initialized: &Initialized, chain: usize) -> usize {
    if initialized.0.contains(chain) {
        counts.get(chain)
    } else {
        0
    }
}

fn poisoned<C: Count>(chains: usize, value: usize) -> Counters<C> {
    let mut counts = Counters::zeros(chains);
    for chain in 0..chains {
        counts.add(chain, value);
    }
    counts
}

fn cleared(chains: usize) -> Initialized {
    Initialized::new(vec![0; chains.div_ceil(64)])
}

/// Every chain reads zero after a clear, whatever the cells held, and its
/// first touch makes the cell itself hold that zero.
fn cleared_tags_read_zero<C: Count>() {
    for chains in [0, 1, 63, 64, 65, 130] {
        let mut counts = poisoned::<C>(chains, 37);
        let mut initialized = cleared(chains);
        for chain in 0..chains {
            assert_eq!(logical(&counts, &initialized, chain), 0);
        }
        let mut admitted = 0;
        for chain in 0..chains {
            initialized
                .touch(&mut counts, chain, || {
                    admitted += 1;
                    Ok::<_, ()>(())
                })
                .unwrap();
            assert_eq!(counts.get(chain), 0);
        }
        assert_eq!(admitted, chains);
    }
}

#[test]
fn cleared_tags_read_zero_at_every_width() {
    cleared_tags_read_zero::<u16>();
    cleared_tags_read_zero::<u32>();
    cleared_tags_read_zero::<usize>();
}

#[test]
fn a_first_touch_leaves_its_word_neighbours_untouched() {
    for chain in [0, 63, 64, 65] {
        let mut counts = poisoned::<u16>(130, 9);
        let mut initialized = cleared(130);
        initialized
            .touch(&mut counts, chain, || Ok::<_, ()>(()))
            .unwrap();
        for other in (0..130).filter(|&other| other != chain) {
            assert_eq!(counts.get(other), 9);
            assert!(!initialized.0.contains(other));
        }
        assert_eq!(counts.get(chain), 0);
        assert!(initialized.0.contains(chain));
    }
}

#[test]
fn a_tagged_cell_keeps_its_count_without_another_admission() {
    let mut counts = poisoned::<u32>(65, 5);
    let mut initialized = cleared(65);
    let mut admitted = 0;
    let mut touch = |counts: &mut Counters<u32>, initialized: &mut Initialized| {
        initialized.touch(counts, 64, || {
            admitted += 1;
            Ok::<_, ()>(())
        })
    };
    touch(&mut counts, &mut initialized).unwrap();
    counts.add(64, 3);
    touch(&mut counts, &mut initialized).unwrap();
    assert_eq!(counts.get(64), 3);
    assert_eq!(admitted, 1);
}

#[test]
fn a_refused_first_touch_writes_neither_cell_nor_tag() {
    let mut counts = poisoned::<usize>(65, 11);
    let mut initialized = cleared(65);
    assert_eq!(
        initialized.touch(&mut counts, 64, || Err("refused")),
        Err("refused")
    );
    assert_eq!(counts.get(64), 11);
    assert!(!initialized.0.contains(64));
    assert_eq!(logical(&counts, &initialized, 64), 0);
}

#[test]
fn allocated_bytes_count_actual_tag_capacity() {
    let initialized = Initialized::new(Vec::with_capacity(3));
    assert_eq!(initialized.allocated_bytes(), 3 * 8);
    assert_eq!(Initialized::default().allocated_bytes(), 0);
}

/// One counter access of a replay: read a count, or count one more neutral.
#[derive(Clone, Copy, Debug)]
enum Access {
    Read(usize),
    Count(usize),
}

fn access(chains: usize) -> impl Strategy<Value = Access> {
    (0..chains, any::<bool>()).prop_map(|(chain, read)| {
        if read {
            Access::Read(chain)
        } else {
            Access::Count(chain)
        }
    })
}

proptest! {
    /// The same access sequence returns the same counts from poisoned cells
    /// behind cleared tags as from eagerly zeroed cells, and the represented
    /// counts agree after every access.
    #[test]
    fn first_touch_replays_the_eager_counts(
        poison in 0..1_000usize,
        accesses in prop::collection::vec(access(130), 0..400),
    ) {
        let mut eager = Counters::<u32>::zeros(130);
        let mut lazy = poisoned::<u32>(130, poison);
        let mut initialized = cleared(130);
        for access in accesses {
            let (chain, count) = match access {
                Access::Read(chain) => (chain, false),
                Access::Count(chain) => (chain, true),
            };
            initialized.touch(&mut lazy, chain, || Ok::<_, ()>(())).unwrap();
            if count {
                eager.add(chain, 1);
                lazy.add(chain, 1);
            }
            prop_assert_eq!(lazy.get(chain), eager.get(chain));
            for other in 0..130 {
                prop_assert_eq!(logical(&lazy, &initialized, other), eager.get(other));
            }
        }
    }
}
