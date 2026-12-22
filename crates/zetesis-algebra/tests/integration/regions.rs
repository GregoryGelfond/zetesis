//! The region traversal is the coverage tree of `Search.lean` walked by a
//! stack: a region is narrowed, refuted, decided outright, or split on its
//! highest open atom with the cut branch first. Every candidate of the root
//! lies in exactly one leaf visited, and the leaves come in the counter's
//! order.

use std::mem::size_of;
use zetesis_algebra::partial_interpretation::Pending;

use zetesis_algebra::Stop;
use zetesis_algebra::{
    partial_interpretation::{Narrowing, PartialInterpretation},
    search::{Candidate, RegionStatistics, Search},
};

/// Every visit of a traversal, with a narrowing that never decides anything.
fn visits(mut traversal: Search) -> Vec<Candidate> {
    let mut visits = Vec::new();
    while let Some(visit) = traversal
        .next(|_| Ok::<_, Stop>(Narrowing::Fixed { changed: false }))
        .unwrap()
    {
        visits.push(visit);
    }
    visits
}

fn held(region: &PartialInterpretation) -> Vec<usize> {
    region.held().collect()
}

#[test]
fn region_retained_bytes_count_both_masks() {
    let empty = PartialInterpretation::new(0).retained_bytes();
    let region = PartialInterpretation::new(65); // two words per mask
    // Two masks (held and cut), two words each, eight bytes a word.
    assert_eq!(
        region.retained_bytes(),
        empty + 2 * 2 * size_of::<u64>() as u128
    );
}

#[test]
fn decisions_preserve_region_retained_bytes() {
    let mut region = PartialInterpretation::new(65);
    let before = region.retained_bytes();
    assert!(region.assign(11, true));
    assert!(region.assign(64, false));
    assert_eq!(region.retained_bytes(), before);
}

#[test]
fn open_atoms_match_the_ascending_universe() {
    for atoms in [0, 1, 63, 64, 65, 127, 128, 129] {
        let region = PartialInterpretation::new(atoms);
        assert_eq!(
            region.open().collect::<Vec<_>>(),
            (0..atoms).collect::<Vec<_>>()
        );
    }
}

#[test]
fn open_atoms_preserve_sparse_positions() {
    let atoms = 257;
    let expected = [0, 63, 64, 192, 255, 256];
    let mut region = PartialInterpretation::new(atoms);
    for atom in (0..atoms).filter(|atom| !expected.contains(atom)) {
        if atom % 2 == 0 {
            assert!(region.assign(atom, true));
        } else {
            assert!(region.assign(atom, false));
        }
    }
    assert_eq!(region.open().collect::<Vec<_>>(), expected);
}

#[test]
fn masked_open_atoms_match_scalar_intersection() {
    for atoms in [0_usize, 1, 63, 64, 65, 127, 128, 129] {
        let mut region = PartialInterpretation::new(atoms);
        for atom in 0..atoms {
            match atom % 3 {
                0 => assert!(region.assign(atom, true)),
                1 => assert!(region.assign(atom, false)),
                _ => {}
            }
        }
        let before = region.clone();
        for words in 0..=atoms.div_ceil(64) + 1 {
            for pattern in [0, 1, u64::MAX, 0xAAAA_AAAA_AAAA_AAAA] {
                let selected = vec![pattern; words];
                let expected = (0..atoms)
                    .filter(|&atom| {
                        region.is_undefined(atom)
                            && selected
                                .get(atom / 64)
                                .is_some_and(|word| word & (1 << (atom % 64)) != 0)
                    })
                    .collect::<Vec<_>>();
                assert_eq!(region.open_in(&selected).collect::<Vec<_>>(), expected);
            }
        }
        assert_eq!(region, before);
    }
}

#[test]
fn mask_words_cover_every_atom() {
    for atoms in [0_usize, 1, 63, 64, 65, 127, 128, 129] {
        assert_eq!(
            PartialInterpretation::new(atoms).mask_words(),
            atoms.div_ceil(64)
        );
    }
}

#[test]
fn open_word_matches_scalar_intersection() {
    for atoms in [0_usize, 1, 63, 64, 65, 127, 128, 129] {
        let mut region = PartialInterpretation::new(atoms);
        for atom in 0..atoms {
            match atom % 3 {
                0 => assert!(region.assign(atom, true)),
                1 => assert!(region.assign(atom, false)),
                _ => {}
            }
        }
        for word in 0..region.mask_words() {
            for selected in [0, 1, u64::MAX, 0xAAAA_AAAA_AAAA_AAAA] {
                let expected = (0..64)
                    .filter(|bit| {
                        let atom = word * 64 + bit;
                        region.is_undefined(atom) && selected & (1 << bit) != 0
                    })
                    .fold(0_u64, |bits, bit| bits | 1 << bit);
                assert_eq!(
                    region.open_word(word, selected),
                    expected,
                    "{atoms} atoms, word {word}"
                );
            }
        }
    }
}

#[test]
fn a_region_holds_cuts_or_leaves_each_atom_open() {
    let mut region = PartialInterpretation::new(3);
    assert!(region.is_undefined(0) && region.is_undefined(1) && region.is_undefined(2));
    assert!(region.assign(1, true));
    assert!(region.assign(2, false));
    assert!(region.is_true(1) && region.is_false(2) && region.is_undefined(0));
    assert!(region.assign(1, true), "holding a held atom is idle");
    assert!(!region.assign(1, false), "cutting a held atom is refused");
    assert!(
        !region.assign(3, true),
        "an atom outside the region is refused"
    );
    assert_eq!(region.value(1), Some(true));
    assert_eq!(region.value(0), None);
    assert_eq!(held(&region), vec![1]);
    assert_eq!(region.open().collect::<Vec<_>>(), vec![0]);
    assert_eq!(region.highest_open(), Some(0));
}

#[test]
fn a_region_reports_its_decisions_with_values_ascending() {
    let mut region = PartialInterpretation::new(3);
    assert!(region.assign(2, true));
    assert!(region.assign(0, false));
    assert!(region.assign(2, true), "an idle hold is not a decision");
    assert_eq!(
        region.decided().collect::<Vec<_>>(),
        vec![(0, false), (2, true)]
    );
    let (cut, held) = region.choose(1);
    assert_eq!(
        cut.decided().collect::<Vec<_>>(),
        vec![(0, false), (1, false), (2, true)]
    );
    assert_eq!(
        held.decided().collect::<Vec<_>>(),
        vec![(0, false), (1, true), (2, true)]
    );
}

#[test]
fn regions_are_equal_by_their_decisions_whatever_their_order() {
    let mut region = PartialInterpretation::new(3);
    assert!(region.assign(2, true));
    assert!(region.assign(0, false));
    let mut other = PartialInterpretation::new(3);
    assert!(other.assign(0, false));
    assert!(other.assign(2, true));
    assert_eq!(other, region);
}

#[test]
fn decision_words_represent_the_exact_region() {
    for atoms in [0_usize, 1, 63, 64, 65, 127, 128, 129] {
        let mut region = PartialInterpretation::new(atoms);
        for atom in 0..atoms {
            match atom % 3 {
                0 => assert!(region.assign(atom, true)),
                1 => assert!(region.assign(atom, false)),
                _ => {}
            }
        }
        let (held, cut) = region.decision_words();
        assert_eq!(held.len(), atoms.div_ceil(64));
        assert_eq!(cut.len(), held.len());
        for atom in 0..atoms {
            let flag = 1_u64 << (atom % 64);
            assert_eq!(held[atom / 64] & flag != 0, atom % 3 == 0);
            assert_eq!(cut[atom / 64] & flag != 0, atom % 3 == 1);
        }
        assert!(held.iter().zip(cut).all(|(held, cut)| held & cut == 0));
        let tail = atoms % 64;
        if tail != 0 {
            let unused = !((1_u64 << tail) - 1);
            assert_eq!((held[held.len() - 1] | cut[cut.len() - 1]) & unused, 0);
        }
    }
}

#[test]
fn a_split_partitions_a_region_on_one_atom_cut_first() {
    let region = PartialInterpretation::new(2);
    let (cut, held) = region.choose(1);
    assert!(cut.is_false(1) && cut.is_undefined(0));
    assert!(held.is_true(1) && held.is_undefined(0));
}

#[test]
#[should_panic(expected = "one of its open atoms")]
fn splitting_an_already_decided_atom_fails_fast() {
    // Deciding an already-decided atom would leave a reader's seen-mask out of
    // step with the region, so it fails fast rather than desynchronising silently.
    let mut region = PartialInterpretation::new(4);
    assert!(region.assign(2, true));
    let _ = region.choose(2);
}

#[test]
#[should_panic(expected = "one of its open atoms")]
fn splitting_an_out_of_range_atom_fails_fast() {
    // Atom 100 is beyond the 65-atom universe but inside the top word; it must
    // fail fast rather than set a phantom tail bit.
    let region = PartialInterpretation::new(65);
    let _ = region.choose(100);
}

#[test]
fn tail_bits_beyond_the_atom_count_are_never_open() {
    // 65 atoms need two 64-bit words; the high bits of the second word are not
    // atoms and must never surface as open.
    let mut region = PartialInterpretation::new(65);
    for atom in 0..65 {
        assert!(region.assign(atom, true));
    }
    assert_eq!(region.highest_open(), None);
    assert_eq!(Pending::new(region.clone(), ()).split_atom(), None);
    assert_eq!(region.open().count(), 0);
    assert_eq!(region.len(), 65);
}

#[test]
fn iteration_reports_only_real_atoms_in_a_partial_word() {
    let mut region = PartialInterpretation::new(63); // a single partial word
    assert!(region.assign(62, true));
    assert_eq!(region.held().collect::<Vec<_>>(), vec![62]);
    assert_eq!(region.open().count(), 62);
    assert!(region.open().all(|atom| atom < 63));
    assert_eq!(region.highest_open(), Some(61));
}

#[test]
fn decided_since_reports_new_decisions_with_values_ascending() {
    let mut region = PartialInterpretation::new(70); // two words
    region.assign(3, true);
    region.assign(65, false);
    let mut seen = vec![0u64; 2];
    assert_eq!(
        region.decided_since(&seen).collect::<Vec<_>>(),
        vec![(3, true), (65, false)]
    );
    region.snapshot_decided(&mut seen);
    // Nothing is new after the snapshot.
    assert_eq!(region.decided_since(&seen).count(), 0);
    // A further decision is the only new one.
    region.assign(10, true);
    assert_eq!(
        region.decided_since(&seen).collect::<Vec<_>>(),
        vec![(10, true)]
    );
}

#[test]
fn decided_since_with_empty_seen_reports_every_decision() {
    let mut region = PartialInterpretation::new(65);
    region.assign(64, false);
    assert_eq!(
        region.decided_since(&[]).collect::<Vec<_>>(),
        vec![(64, false)]
    );
}

#[test]
fn a_short_snapshot_records_only_its_available_words() {
    let mut region = PartialInterpretation::new(130);
    assert!(region.assign(0, true));
    assert!(region.assign(63, false));
    assert!(region.assign(64, true));
    assert!(region.assign(129, false));
    let mut seen = [u64::MAX; 2];
    region.snapshot_decided(&mut seen);
    assert_eq!(seen, [1 | (1 << 63), 1]);
    assert_eq!(
        region.decided_since(&seen).collect::<Vec<_>>(),
        vec![(129, false)]
    );
}

#[test]
fn a_snapshot_leaves_excess_destination_words_unchanged() {
    let mut region = PartialInterpretation::new(65);
    assert!(region.assign(64, true));
    let mut seen = [u64::MAX; 3];
    region.snapshot_decided(&mut seen);
    assert_eq!(seen, [0, 1, u64::MAX]);
}

#[test]
fn an_empty_snapshot_destination_leaves_every_decision_unseen() {
    let mut region = PartialInterpretation::new(65);
    assert!(region.assign(64, false));
    let mut seen = [];
    region.snapshot_decided(&mut seen);
    assert_eq!(
        region.decided_since(&seen).collect::<Vec<_>>(),
        vec![(64, false)]
    );
}

#[test]
fn decided_since_ignores_nonatom_seen_bits() {
    let mut region = PartialInterpretation::new(65);
    assert!(region.assign(0, true));
    assert!(region.assign(64, false));
    // The partial word's tail and a whole excess word cannot hide either atom.
    let seen = [0, !1, u64::MAX];
    assert_eq!(
        region.decided_since(&seen).collect::<Vec<_>>(),
        vec![(0, true), (64, false)]
    );
}

#[test]
fn a_fully_decided_region_has_no_open_atom_to_split() {
    let mut region = PartialInterpretation::new(3);
    assert_eq!(region.highest_open(), Some(2));
    assert!(region.assign(2, true));
    assert_eq!(region.highest_open(), Some(1));
    assert!(region.assign(1, true));
    assert!(region.assign(0, false));
    assert_eq!(region.highest_open(), None);
    assert_eq!(Pending::new(region.clone(), ()).split_atom(), None);
}

#[test]
fn a_split_decides_the_atom_both_ways_and_drops_the_preference() {
    let mut entry = Pending::new(PartialInterpretation::new(4), ());
    entry.prefer(1);
    assert_eq!(entry.split_atom(), Some(1));
    let (cut, held) = entry.split_with(3, |()| ((), ()));
    assert!(cut.region.is_false(3) && held.region.is_true(3));
    // Neither child inherits the parent's preference; each falls back to its
    // highest open atom.
    assert_eq!(cut.split_atom(), Some(2));
    assert_eq!(held.split_atom(), Some(2));
}

#[test]
fn every_leaf_is_visited_in_counter_order() {
    let traversal = Search::new(PartialInterpretation::new(2));
    let leaves: Vec<Vec<usize>> = visits(traversal)
        .iter()
        .map(|Candidate(region, ())| held(region))
        .collect();
    // Empty, {0}, {1}, {0,1}: atom 0 is the low bit of the counter.
    assert_eq!(leaves, vec![vec![], vec![0], vec![1], vec![0, 1]]);
}

#[test]
fn a_narrowing_that_decides_an_atom_keeps_splitting_below_it() {
    // Narrowing cuts atom 0 whenever atom 2 is held: the held branch then
    // has one open atom left, which is split, and no leaf holds 0 and 2.
    let mut traversal = Search::new(PartialInterpretation::new(3));
    let mut leaves = Vec::new();
    while let Some(Candidate(region, ())) = traversal
        .next(|entry| {
            let region = &mut entry.region;
            if region.is_true(2) && region.is_undefined(0) {
                assert!(region.assign(0, false));
                Ok::<_, Stop>(Narrowing::Fixed { changed: true })
            } else {
                Ok(Narrowing::Fixed { changed: false })
            }
        })
        .unwrap()
    {
        leaves.push(held(&region));
    }
    assert_eq!(
        leaves,
        vec![vec![], vec![0], vec![1], vec![0, 1], vec![2], vec![1, 2]]
    );
}

#[test]
fn a_refuted_region_is_skipped_with_its_whole_subtree() {
    let mut traversal = Search::new(PartialInterpretation::new(3));
    let mut leaves = Vec::new();
    while let Some(visit) = traversal
        .next(|entry| {
            let region = &mut entry.region;
            if region.is_true(2) {
                Ok::<_, Stop>(Narrowing::Inconsistent)
            } else {
                Ok(Narrowing::Fixed { changed: false })
            }
        })
        .unwrap()
    {
        let Candidate(region, ()) = visit;
        leaves.push(held(&region));
    }
    assert_eq!(leaves, vec![vec![], vec![0], vec![1], vec![0, 1]]);
    let statistics = traversal.statistics();
    assert_eq!(statistics.refuted, 1);
    assert_eq!(statistics.leaves, 4);
    // The root, its two children, and the cut child's subtree of six.
    assert_eq!(statistics.regions, 1 + 2 + 6);
}

#[test]
fn splits_since_counts_the_splits_after_its_snapshot() {
    // Narrowing refutes a region that decides atoms 1 and 2 alike. Before
    // the first leaf, {1}, three regions split and the one cutting 1 and 2
    // is refuted; after it two more split, three leaves follow and the one
    // holding 1 and 2 is refuted. Splits, refutations and leaves all occur
    // on both sides of the snapshot.
    let narrow = |entry: &mut Pending<()>| {
        let region = &entry.region;
        let alike =
            (region.is_false(1) && region.is_false(2)) || (region.is_true(1) && region.is_true(2));
        Ok::<_, Stop>(if alike {
            Narrowing::Inconsistent
        } else {
            Narrowing::Fixed { changed: false }
        })
    };
    let mut traversal = Search::new(PartialInterpretation::new(3));
    assert!(traversal.next(narrow).unwrap().is_some());
    let before = traversal.statistics();
    assert_eq!(
        (before.regions, before.refuted, before.leaves),
        (5, 1, 1),
        "three splits, a refutation and a leaf precede the snapshot"
    );
    while traversal.next(narrow).unwrap().is_some() {}
    let after = traversal.statistics();
    assert_eq!(after.splits_since(before), 2);
    assert_eq!(after.splits_since(RegionStatistics::default()), 5);
}

#[test]
fn a_decided_root_is_one_leaf() {
    let mut root = PartialInterpretation::new(2);
    assert!(root.assign(0, true) && root.assign(1, false));
    let leaves: Vec<Vec<usize>> = visits(Search::new(root))
        .iter()
        .map(|Candidate(region, ())| held(region))
        .collect();
    assert_eq!(leaves, vec![vec![0]]);
}

#[test]
fn a_stopped_narrowing_stops_the_traversal_and_keeps_the_region() {
    let mut traversal = Search::new(PartialInterpretation::new(2));
    assert_eq!(
        traversal.next(|_| Err(Stop::WorkLimit)).unwrap_err(),
        Stop::WorkLimit
    );
    // The region whose narrowing stopped is visited again on the next call.
    let visits = visits(traversal);
    assert_eq!(visits.len(), 4);
}

#[test]
fn a_narrowing_may_choose_the_split_atom() {
    // Preferring atom 0 at every region visits the leaves with atom 0 as
    // the high bit of the order: empty, {1}, {0}, {0,1}.
    let mut traversal = Search::new(PartialInterpretation::new(2));
    let mut leaves = Vec::new();
    while let Some(visit) = traversal
        .next(|entry| {
            entry.prefer(0);
            Ok::<_, Stop>(Narrowing::Fixed { changed: false })
        })
        .unwrap()
    {
        let Candidate(region, ()) = visit;
        leaves.push(held(&region));
    }
    assert_eq!(leaves, vec![vec![], vec![1], vec![0], vec![0, 1]]);
    let mut entry = Pending::new(PartialInterpretation::new(2), ());
    entry.prefer(1);
    assert!(entry.region.assign(1, true));
    assert_eq!(entry.split_atom(), Some(0), "a decided preference lapses");
}

#[test]
fn each_leaf_carries_the_state_of_its_own_lineage() {
    // A split clones the state into both children. The state counts the
    // regions on its own lineage: each narrowing adds one, so a leaf at
    // depth two has seen three regions, and siblings do not see each
    // other's count.
    let mut traversal = Search::with_state(PartialInterpretation::new(2), 0usize);
    let mut depths = Vec::new();
    while let Some(visit) = traversal
        .next(|entry| {
            entry.state += 1;
            Ok::<_, Stop>(Narrowing::Fixed { changed: false })
        })
        .unwrap()
    {
        let Candidate(_, seen) = visit;
        depths.push(seen);
    }
    assert_eq!(depths, vec![3, 3, 3, 3]);
}

#[test]
fn a_traversal_from_a_narrowed_root_does_not_narrow_it_again() {
    // The caller narrowed the root before the traversal began: the root is
    // split without a narrowing, and every region below it is narrowed
    // once.
    let mut traversal = Search::with_narrowed_root(Pending::new(PartialInterpretation::new(2), ()));
    let mut narrowed = Vec::new();
    while traversal
        .next(|entry| {
            let region = &mut entry.region;
            narrowed.push(region.decided().collect::<Vec<_>>());
            Ok::<_, Stop>(Narrowing::Fixed { changed: false })
        })
        .unwrap()
        .is_some()
    {}
    // The root's two children, cut then held, each before its two leaves.
    assert_eq!(
        narrowed,
        vec![
            vec![(1, false)],
            vec![(0, false), (1, false)],
            vec![(0, true), (1, false)],
            vec![(1, true)],
            vec![(0, false), (1, true)],
            vec![(0, true), (1, true)],
        ]
    );
    assert_eq!(traversal.statistics().regions, 7);
    assert_eq!(traversal.statistics().leaves, 4);
}

#[test]
fn held_first_reverses_an_unrestricted_traversal() {
    let cut = visits(Search::new(PartialInterpretation::new(4)));
    let held = visits(Search::new(PartialInterpretation::new(4)).with_held_first());
    assert_eq!(held, cut.into_iter().rev().collect::<Vec<_>>());
}

#[test]
fn held_first_preserves_refuted_coverage_and_lineage() {
    fn family(held_first: bool) -> (Vec<Vec<usize>>, zetesis_algebra::search::RegionStatistics) {
        let mut walk = Search::with_state(PartialInterpretation::new(4), 0_usize);
        if held_first {
            walk = walk.with_held_first();
        }
        let mut family = Vec::new();
        while let Some(visit) = walk
            .next(|entry| {
                let (region, depth) = entry.parts_mut();
                *depth += 1;
                if region.is_true(3) && region.is_true(2) {
                    Ok::<_, Stop>(Narrowing::Inconsistent)
                } else {
                    Ok(Narrowing::Fixed { changed: false })
                }
            })
            .unwrap()
        {
            let Candidate(region, depth) = visit;
            assert_eq!(depth, 5, "only this leaf's lineage updates its state");
            family.push(region.held().collect());
        }
        family.sort();
        (family, walk.statistics())
    }
    let cut = family(false);
    let held = family(true);
    assert_eq!(held, cut);
    assert_eq!(held.0.len(), 12);
    assert_eq!(held.1.refuted, 1);
}

#[test]
fn held_first_keeps_a_refused_region_pending() {
    let mut walk = Search::new(PartialInterpretation::new(3)).with_held_first();
    assert_eq!(walk.next(|_| Err(Stop::WorkLimit)), Err(Stop::WorkLimit));
    let after_refusal = visits(walk);
    let complete = visits(Search::new(PartialInterpretation::new(3)).with_held_first());
    assert_eq!(after_refusal, complete);
    assert_eq!(after_refusal.len(), 8);
}

#[test]
fn surrendered_regions_list_the_next_visit_last() {
    let mut traversal = Search::new(PartialInterpretation::new(2));
    let first = traversal
        .next(|_| Ok::<_, Stop>(Narrowing::Fixed { changed: false }))
        .unwrap();
    assert!(matches!(first, Some(Candidate(region, ())) if held(&region).is_empty()));
    assert_eq!(traversal.pending(), 2);
    let pending = traversal.surrender();
    // The older region is the root's held child; the newer, on top, is the
    // leaf {0} the counter's order visits next.
    assert!(pending[0].region.is_true(1) && pending[0].region.is_undefined(0));
    assert_eq!(held(&pending[1].region), vec![0]);
    assert!(pending[1].split_atom().is_none());
}

#[test]
fn a_surrendering_traversal_ends_with_its_statistics() {
    let mut traversal = Search::new(PartialInterpretation::new(2));
    traversal
        .next(|_| Ok::<_, Stop>(Narrowing::Fixed { changed: false }))
        .unwrap();
    let visited = traversal.statistics();
    assert!(!traversal.surrender().is_empty());
    assert_eq!(traversal.pending(), 0);
    assert_eq!(
        traversal.next(|_| -> Result<Narrowing, Stop> { panic!("nothing is left to narrow") }),
        Ok(None)
    );
    assert_eq!(traversal.statistics(), visited);
}

#[test]
fn surrendered_regions_cover_the_leaves_not_yet_visited() {
    // Visit two leaves, then walk each surrendered region as its own root:
    // together the leaves are the root's, each once.
    let mut traversal = Search::new(PartialInterpretation::new(4));
    let mut leaves = Vec::new();
    for _ in 0..2 {
        let Some(Candidate(region, ())) = traversal
            .next(|_| Ok::<_, Stop>(Narrowing::Fixed { changed: false }))
            .unwrap()
        else {
            panic!("a leaf remains")
        };
        leaves.push(held(&region));
    }
    for entry in traversal.surrender() {
        for visit in visits(Search::with_entry(entry)) {
            let Candidate(region, ()) = visit;
            leaves.push(held(&region));
        }
    }
    leaves.sort();
    let mut every: Vec<Vec<usize>> = (0..16_usize)
        .map(|mask| (0..4).filter(|atom| mask & (1 << atom) != 0).collect())
        .collect();
    every.sort();
    assert_eq!(leaves, every);
}

#[test]
fn a_stopped_narrowing_surrenders_its_region() {
    let mut traversal = Search::new(PartialInterpretation::new(2));
    assert_eq!(
        traversal.next(|_| Err::<Narrowing, _>(Stop::WorkLimit)),
        Err(Stop::WorkLimit)
    );
    let pending = traversal.surrender();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].region, PartialInterpretation::new(2));
}

#[test]
fn fallible_open_regions_match_the_default_constructor() {
    for atoms in [0, 1, 63, 64, 65, 127, 128, 129] {
        assert_eq!(
            PartialInterpretation::try_new(atoms).unwrap(),
            PartialInterpretation::new(atoms)
        );
    }
}

#[derive(Debug, PartialEq, Eq)]
enum ConstructionFailure {
    Stopped(Stop),
    Work(usize),
    Storage(usize),
}

impl From<Stop> for ConstructionFailure {
    fn from(stop: Stop) -> Self {
        Self::Stopped(stop)
    }
}

#[derive(Default)]
struct Construction {
    work: u64,
    work_calls: usize,
    storage_calls: usize,
    storage: Vec<u128>,
}

fn record_work(state: &mut Construction, work: u64) {
    state.work += work;
    state.work_calls += 1;
}

fn record_storage(state: &mut Construction, bytes: u128) {
    state.storage.push(bytes);
    state.storage_calls += 1;
}

#[test]
fn metered_open_regions_charge_their_initialization() {
    for atoms in [0_usize, 1, 63, 64, 65, 127, 128, 129] {
        let mut state = Construction::default();
        let region = PartialInterpretation::try_new_with(
            atoms,
            &mut state,
            &mut |state, work| {
                record_work(state, work);
                Ok::<_, ConstructionFailure>(())
            },
            &mut |state, bytes| {
                record_storage(state, bytes);
                Ok::<_, ConstructionFailure>(())
            },
        )
        .unwrap();
        assert_eq!(region, PartialInterpretation::new(atoms));
        assert_eq!(
            state.work,
            11 + 4 * u64::try_from(atoms.div_ceil(64)).unwrap()
        );
    }
}

#[test]
fn mask_capacity_observations_include_the_live_header() {
    let mut state = Construction::default();
    let region = PartialInterpretation::try_new_with(
        65,
        &mut state,
        &mut |state, work| {
            record_work(state, work);
            Ok::<_, ConstructionFailure>(())
        },
        &mut |state, bytes| {
            record_storage(state, bytes);
            Ok::<_, ConstructionFailure>(())
        },
    )
    .unwrap();
    let record = size_of::<PartialInterpretation>() as u128;
    let vector = size_of::<Vec<u64>>() as u128;
    let mask = 2 * size_of::<u64>() as u128;
    assert_eq!(state.storage.len(), 5);
    assert_eq!(state.storage[0], record + vector + mask);
    assert!(state.storage[1] >= state.storage[0]);
    assert_eq!(state.storage[2], record + vector + 2 * mask);
    assert!(state.storage[3] >= state.storage[2]);
    assert_eq!(state.storage[4], region.retained_bytes());
}

#[test]
fn work_refusal_precedes_any_mask_initialization() {
    let mut state = Construction::default();
    let result = PartialInterpretation::try_new_with(
        usize::MAX,
        &mut state,
        &mut |state, _| {
            state.work_calls += 1;
            Err(ConstructionFailure::Work(0))
        },
        &mut |state, bytes| {
            record_storage(state, bytes);
            Ok::<_, ConstructionFailure>(())
        },
    );
    assert_eq!(result, Err(ConstructionFailure::Work(0)));
    assert_eq!(state.work, 0);
    assert_eq!(state.work_calls, 1);
    assert_eq!(state.storage_calls, 1);
}

#[test]
fn each_work_refusal_retains_only_completed_initialization() {
    let chunks = [3, 2, 2, 2, 3, 2, 2, 2, 1];
    for refused in 0..chunks.len() {
        let mut state = Construction::default();
        let result = PartialInterpretation::try_new_with(
            65,
            &mut state,
            &mut |state, work| {
                let call = state.work_calls;
                state.work_calls += 1;
                if call == refused {
                    return Err(ConstructionFailure::Work(call));
                }
                state.work += work;
                Ok(())
            },
            &mut |state, bytes| {
                record_storage(state, bytes);
                Ok::<_, ConstructionFailure>(())
            },
        );
        assert_eq!(result, Err(ConstructionFailure::Work(refused)));
        assert_eq!(state.work, chunks[..refused].iter().sum());
        assert_eq!(state.work_calls, refused + 1);
    }
}

#[test]
fn storage_refusal_does_not_charge_the_next_initialization() {
    for (refused, expected_work) in [0, 3, 9, 12, 18].into_iter().enumerate() {
        let mut state = Construction::default();
        let result = PartialInterpretation::try_new_with(
            65,
            &mut state,
            &mut |state, work| {
                record_work(state, work);
                Ok::<_, ConstructionFailure>(())
            },
            &mut |state, _| {
                let call = state.storage_calls;
                state.storage_calls += 1;
                if call == refused {
                    Err(ConstructionFailure::Storage(call))
                } else {
                    Ok(())
                }
            },
        );
        assert_eq!(result, Err(ConstructionFailure::Storage(refused)));
        assert_eq!(state.work, expected_work);
        assert_eq!(state.storage_calls, refused + 1);
    }
}

#[test]
fn region_identity_does_not_depend_on_walk_preference() {
    let mut left = Pending::new(PartialInterpretation::new(4), ());
    let mut right = Pending::new(PartialInterpretation::new(4), ());
    left.prefer(0);
    right.prefer(2);
    assert_eq!(left.region, right.region);
    assert_eq!(left.split_atom(), Some(0));
    assert_eq!(right.split_atom(), Some(2));
    assert!(right.region.assign(1, false));
    assert_ne!(left.region, right.region);
}

#[test]
fn a_surrendered_entry_keeps_its_preference_on_restart() {
    let mut original = Search::new(PartialInterpretation::new(3));
    assert_eq!(
        original.next(|entry| {
            entry.prefer(0);
            Err::<Narrowing, _>(Stop::WorkLimit)
        }),
        Err(Stop::WorkLimit)
    );
    let mut pending = original.surrender();
    assert_eq!(pending.len(), 1);
    let entry = pending.pop().unwrap();
    assert_eq!(entry.split_atom(), Some(0));
    let resumed = visits(Search::with_narrowed_root(entry));
    // The root splits on its preferred atom 0: four leaves without it, then
    // four with it.
    let holds_zero: Vec<bool> = resumed
        .iter()
        .map(|Candidate(region, ())| region.is_true(0))
        .collect();
    assert_eq!(
        holds_zero,
        [false, false, false, false, true, true, true, true]
    );
}

#[test]
fn an_invalid_preference_uses_the_highest_open_atom() {
    let mut entry = Pending::new(PartialInterpretation::new(4), ());
    entry.prefer(0);
    assert_eq!(entry.split_atom(), Some(0));
    entry.prefer(4);
    assert_eq!(entry.split_atom(), Some(3));
    entry.prefer(1);
    assert!(entry.region.assign(1, false));
    assert_eq!(entry.split_atom(), Some(3));
}
