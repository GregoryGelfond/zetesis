use super::*;
use crate::regions::Meter;
use crate::regions::counters::Initialized;
use zetesis_algebra::Failure;

#[test]
fn clearing_a_queue_costs_one_visit_whatever_its_length() {
    for length in [1, 2, 1_000] {
        let mut values = vec![7_u64; length];
        let capacity = values.capacity();
        let mut work = Meter::local(u64::MAX);
        let mut remaining = 5;
        let mut peak = 0;
        clear(
            &mut values,
            &mut Event::new(&mut work, &mut remaining, 0, &mut peak),
        )
        .unwrap();
        assert_eq!(values, [] as [u64; 0]);
        assert_eq!(values.capacity(), capacity);
        assert_eq!((work.charged(), remaining), (1, 4));
    }
}

#[test]
fn an_empty_queue_clears_without_a_visit() {
    let mut values: Vec<usize> = Vec::with_capacity(3);
    let mut work = Meter::local(0);
    let mut remaining = 0;
    let mut peak = 0;
    clear(
        &mut values,
        &mut Event::new(&mut work, &mut remaining, 0, &mut peak),
    )
    .unwrap();
    assert_eq!((work.charged(), values.capacity()), (0, 3));
}

#[test]
fn a_refused_clear_leaves_the_queue_intact() {
    let mut values = vec![1, 2, 3];
    let mut work = Meter::local(u64::MAX);
    let mut remaining = 0;
    let mut peak = 0;
    assert_eq!(
        clear(
            &mut values,
            &mut Event::new(&mut work, &mut remaining, 0, &mut peak)
        ),
        Err(Refusal::Declined(Decline::Work))
    );
    assert_eq!(values, vec![1, 2, 3]);
    assert_eq!(work.charged(), 0);
}

#[test]
fn a_full_queue_declines_before_growth_or_debit() {
    let mut values = Vec::with_capacity(2);
    values.resize(values.capacity(), 7);
    let capacity = values.capacity();
    let mut work = Meter::local(u64::MAX);
    let mut remaining = 10;
    let mut peak = 0;
    assert_eq!(
        push(
            &mut values,
            9,
            &mut Event::new(&mut work, &mut remaining, 0, &mut peak)
        ),
        Err(Refusal::Declined(Decline::Capacity))
    );
    assert_eq!(values.len(), capacity);
    assert_eq!(values.capacity(), capacity);
    assert!(values.iter().all(|value| *value == 7));
    assert_eq!(work.charged(), 0);
    assert_eq!(remaining, 10);
    assert_eq!(peak, 0);
}

#[test]
fn zeroing_failure_keeps_exact_prefix_and_global_error() {
    let mut values = vec![8, 9, 10];
    let capacity = values.capacity();
    let mut work = Meter::local(2);
    let mut remaining = 10;
    let mut peak = 0;
    assert_eq!(
        zero_words(
            &mut values,
            3,
            &mut Event::new(&mut work, &mut remaining, 0, &mut peak)
        ),
        Err(Refusal::Global(Failure::Stopped(Stop::WorkLimit)))
    );
    assert_eq!(values, vec![0, 0, 10]);
    assert_eq!(values.capacity(), capacity);
    assert_eq!(work.charged(), 2);
    assert_eq!(remaining, 8);
    let mut work = Meter::local(3);
    zero_words(
        &mut values,
        3,
        &mut Event::new(&mut work, &mut remaining, 0, &mut peak),
    )
    .unwrap();
    assert_eq!(values, vec![0, 0, 0]);
    assert_eq!(work.charged(), 3);
    assert_eq!(remaining, 5);
}

fn support_positions() -> [crate::regions::support::Progress; 4] {
    use crate::regions::support::Progress;
    [
        Progress::Vacant,
        Progress::Small(vec![[u16::MAX; 2]; 2]),
        Progress::Medium(vec![[u32::MAX; 2]; 2]),
        Progress::Wide(vec![[usize::MAX; 2]; 2]),
    ]
}

fn support_storage(
    progress: &crate::regions::support::Progress,
) -> Option<(*const (), usize, usize)> {
    use crate::regions::support::Progress;
    match progress {
        Progress::Vacant => None,
        Progress::Small(rows) => Some((rows.as_ptr().cast(), rows.len(), rows.capacity())),
        Progress::Medium(rows) => Some((rows.as_ptr().cast(), rows.len(), rows.capacity())),
        Progress::Wide(rows) => Some((rows.as_ptr().cast(), rows.len(), rows.capacity())),
    }
}

fn atom_reset(
    progress: crate::regions::support::Progress,
) -> (Narrower, Known<u16>, CommonScratch) {
    use crate::regions::Width;
    let theory =
        crate::test_support::theory(2, vec![crate::Node::atom(0), crate::Node::atom(1)], vec![]);
    let index = Narrower::new(&theory);
    let Width::Compact16(mut known) = index.knowledge().width else {
        panic!("two isolated atoms use compact knowledge");
    };
    known.masks.words.storage_mut().fill(u64::MAX);
    known.unknown.add(0, 7);
    known.unknown.add(1, 9);
    known.seeded = true;
    known.founded_closed = true;
    known.shortened = true;
    known.support_progress = progress;
    let mut common = CommonScratch::default();
    common.prepare(2);
    common.pending.storage_mut().fill(u64::MAX);
    common.matching = true;
    common.match_dirty = true;
    (index, known, common)
}

#[test]
fn original_reset_leaves_unused_state_in_twelve_visits() {
    for progress in support_positions() {
        let saved = progress.clone();
        let bytes = progress.allocated_bytes();
        let storage = support_storage(&progress);
        let (index, mut known, mut common) = atom_reset(progress);
        // Five mask words, three known flags, one pending word, two matching
        // flags and end_local: 12. Ranking cells and witness generations stay
        // untouched. Omitting ranking removes two clears and six source visits.
        let mut work = Meter::local(12);
        let mut remaining = 12;
        let mut peak = 0;
        index
            .reset_used(
                &mut known,
                &mut common,
                &mut Initialized::default(),
                &mut Event::new(&mut work, &mut remaining, 0, &mut peak),
            )
            .unwrap();
        assert_eq!(work.charged(), 12);
        assert_eq!(remaining, 0);
        assert_eq!(peak, 0);
        assert_eq!(known.support_progress, saved);
        assert_eq!(known.support_progress.allocated_bytes(), bytes);
        assert_eq!(support_storage(&known.support_progress), storage);
        assert!(known.masks.words.iter().all(|word| *word == 0));
        assert_eq!(known.unknown.get(0), 7);
        assert_eq!(known.unknown.get(1), 9);
        assert!(!known.seeded && !known.founded_closed && !known.shortened);
        assert!(!common.matching && !common.match_dirty);
        assert!(common.pending.iter().all(|word| *word == 0));
    }
}

#[test]
fn every_reset_refusal_prefix_preserves_retained_support_cursors() {
    for allowed in 0..12 {
        for local in [false, true] {
            let progress = crate::regions::support::Progress::Small(vec![[u16::MAX; 2]; 2]);
            let saved = progress.clone();
            let bytes = progress.allocated_bytes();
            let storage = support_storage(&progress);
            let (index, mut known, mut common) = atom_reset(progress);
            let mut work = Meter::local(if local { u64::MAX } else { allowed });
            let initial = if local { allowed } else { 100 };
            let mut remaining = initial;
            let mut peak = 0;
            let result = index.reset_used(
                &mut known,
                &mut common,
                &mut Initialized::default(),
                &mut Event::new(&mut work, &mut remaining, 0, &mut peak),
            );
            let expected = if local {
                Refusal::Declined(Decline::Work)
            } else {
                Refusal::Global(Failure::Stopped(Stop::WorkLimit))
            };
            assert_eq!(result, Err(expected));
            assert_eq!(work.charged(), allowed);
            assert_eq!(remaining, initial - allowed);
            assert_eq!(known.support_progress, saved);
            assert_eq!(known.support_progress.allocated_bytes(), bytes);
            assert_eq!(support_storage(&known.support_progress), storage);
            assert_eq!(known.unknown.get(0), 7);
            assert_eq!(known.unknown.get(1), 9);
        }
    }
}

/// `chains` binary disjunctions over distinct atom pairs, each an asserted
/// root, with every count cell poisoned. Flat chains have no witnesses.
fn chain_reset(chains: usize) -> (Narrower, Known<u16>, CommonScratch) {
    use crate::regions::Width;
    let atoms = chains + 1;
    let mut nodes: Vec<_> = (0..atoms).map(crate::Node::atom).collect();
    nodes.extend((0..chains).map(|chain| crate::Node::or_pair([chain, chain + 1])));
    let theory = crate::test_support::theory(atoms, nodes, (atoms..atoms + chains).collect());
    let index = Narrower::new(&theory);
    assert_eq!(index.chains.len(), chains);
    assert_eq!(index.witness_chains, [] as [u8; 0]);
    let Width::Compact16(mut known) = index.knowledge().width else {
        panic!("small disjunctions use compact knowledge");
    };
    for chain in 0..chains {
        known.neutral_operands.add(chain, 2);
    }
    let mut common = CommonScratch::default();
    common.prepare(atoms);
    (index, known, common)
}

/// The documented reset tariff of `chain_reset` apart from the tag words:
/// one visit per mask word, three flags, the pending atom words, the two
/// matching flags and `end_local`. Its queues are empty and it has no rows.
fn reset_without_tags(known: &Known<u16>, atoms: usize) -> u64 {
    (known.masks.words.len() + 3 + flag_words(atoms) + 3) as u64
}

#[test]
fn a_first_reset_fills_one_tag_word_per_sixty_four_chains() {
    for chains in [1, 63, 64, 65, 130] {
        let (index, mut known, mut common) = chain_reset(chains);
        let words = flag_words(chains);
        let mut initialized = Initialized::new(Vec::with_capacity(words));
        let mut work = Meter::local(u64::MAX);
        let (mut remaining, mut peak) = (u64::MAX, 0);
        index
            .reset_used(
                &mut known,
                &mut common,
                &mut initialized,
                &mut Event::new(&mut work, &mut remaining, 0, &mut peak),
            )
            .unwrap();
        assert_eq!(
            work.charged(),
            reset_without_tags(&known, chains + 1) + words as u64
        );
        assert_eq!(initialized.words_mut(), &vec![0; words]);
    }
}

#[test]
fn a_later_reset_clears_the_tags_and_leaves_count_cells() {
    let (index, mut known, mut common) = chain_reset(65);
    let mut initialized = Initialized::new(vec![u64::MAX, 1]);
    let mut work = Meter::local(u64::MAX);
    let (mut remaining, mut peak) = (u64::MAX, 0);
    index
        .reset_used(
            &mut known,
            &mut common,
            &mut initialized,
            &mut Event::new(&mut work, &mut remaining, 0, &mut peak),
        )
        .unwrap();
    assert_eq!(work.charged(), reset_without_tags(&known, 66) + 2);
    assert_eq!(initialized.words_mut(), &vec![0, 0]);
    assert!((0..65).all(|chain| known.neutral_operands.get(chain) == 2));
}

#[test]
fn unadmitted_tags_decline_without_growth() {
    let (index, mut known, mut common) = chain_reset(65);
    let mut initialized = Initialized::new(Vec::with_capacity(1));
    let mut work = Meter::local(u64::MAX);
    let (mut remaining, mut peak) = (u64::MAX, 0);
    let result = index.reset_used(
        &mut known,
        &mut common,
        &mut initialized,
        &mut Event::new(&mut work, &mut remaining, 0, &mut peak),
    );
    assert_eq!(result, Err(Refusal::Declined(Decline::Capacity)));
    assert!(initialized.words_mut().capacity() < 2);
    assert_eq!(work.charged(), known.masks.words.len() as u64);
}
