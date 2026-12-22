use std::mem::size_of;

use super::{Counters, Knowledge, Known, KnownMut, Width};

/// The compact-width closure state the test theories' knowledge uses.
fn compact<C: zetesis_algebra::Class>(knowledge: &Knowledge<C>) -> &Known<u16> {
    match &knowledge.width {
        Width::Compact16(known) => known,
        Width::Compact32(_) | Width::Native(_) => panic!("the test theories use compact counters"),
    }
}

/// The compact view for an ordinary narrowing or a fixture's mask writes.
fn compact_mut<C: zetesis_algebra::Class>(
    knowledge: &mut Knowledge<C>,
) -> KnownMut<'_, u16, super::reason_hooks::NoLog> {
    compact_known(knowledge).borrow()
}

/// The owned compact record, whose counts a fixture writes directly; a
/// narrowing's borrowed view reads them only through its hooks.
fn compact_known<C: zetesis_algebra::Class>(knowledge: &mut Knowledge<C>) -> &mut Known<u16> {
    match &mut knowledge.width {
        Width::Compact16(known) => known,
        Width::Compact32(_) | Width::Native(_) => panic!("the test theories use compact counters"),
    }
}

mod body_wakeups;
mod chain_links;
mod chains;
mod circular_support;
mod cloning;
mod competing_heads;
mod contradictions;
mod copy_costs;
mod counters;
mod implications;
mod masks;
mod metering;
mod typed_meter;
mod preference;
mod producer_owner;
mod rechecks;
mod scratch;
mod secondary_preference;
mod settled;
mod units;

mod used_cores;

/// A held root forces a chain of implications `a0 → a1 → … → a{n-1}`, so the
/// closure reads every node and parent: a predictable number of charges.
fn implication_chain(atoms: usize) -> crate::Theory {
    let mut nodes: Vec<crate::Node> = (0..atoms).map(crate::Node::atom).collect();
    let mut roots = vec![0];
    for atom in 0..atoms - 1 {
        roots.push(nodes.len());
        nodes.push(crate::Node::implies(atom, atom + 1));
    }
    crate::Theory::new(
        atoms,
        crate::FormulaParts::new(nodes, vec![]).unwrap(),
        roots,
        crate::AdmissionLimits::default(),
    )
    .unwrap()
}

fn shared_occurrences() -> crate::Theory {
    crate::Theory::new(
        4,
        crate::FormulaParts::new(
            vec![
                crate::Node::atom(0),
                crate::Node::atom(0),
                crate::Node::atom(1),
                crate::Node::atom(2),
                crate::Node::or_pair([0, 1]),
                crate::Node::or_pair([4, 2]),
                crate::Node::implies(0, 0),
                crate::Node::implies(1, 3),
                crate::Node::implies(1, 3),
            ],
            vec![],
        )
        .unwrap(),
        vec![5, 6, 7, 8],
        crate::AdmissionLimits::default(),
    )
    .unwrap()
}

#[test]
fn compact_narrower_keeps_shared_and_aliased_occurrences() {
    let theory = shared_occurrences();
    let index = super::Narrower::try_new(&theory).unwrap();
    // Chain 5 absorbs node 4. Its distinct leaves 0 and 1 both name atom 0,
    // while implication 6 reads node 0 on both sides and contributes once.
    assert_eq!(
        index.parents.iter().collect::<Vec<_>>(),
        vec![
            &[5, 6][..],
            &[5, 7, 8][..],
            &[5][..],
            &[7, 8][..],
            &[][..],
            &[][..],
            &[][..],
            &[][..],
            &[][..],
        ]
    );
    assert_eq!(
        index.atom_nodes.iter().collect::<Vec<_>>(),
        vec![&[0, 1][..], &[2][..], &[3][..], &[][..]]
    );
    assert_eq!(
        index.atom_operands.iter().collect::<Vec<_>>(),
        vec![
            &[][..],
            &[][..],
            &[][..],
            &[][..],
            &[][..],
            &[0, 0, 1][..],
            &[0][..],
            &[0, 2][..],
            &[0, 2][..],
        ]
    );
    let knowledge = index.knowledge();
    let unknown: Vec<_> = (0..4)
        .map(|atom| compact(&knowledge).unknown.get(atom))
        .collect();
    assert_eq!(unknown, [5, 1, 2, 0]);
    assert_eq!(index.work(), 9 + 10);
}

#[test]
fn compact_support_keeps_original_producer_occurrences() {
    let theory = shared_occurrences();
    let extracted = super::producers(
        &theory,
        super::RegionLimits::default(),
        &zetesis_algebra::Cancellation::default(),
    )
    .unwrap();
    let producers = extracted.producers.unwrap();
    // The head-set extraction coalesces atom 0 in the first disjunction as
    // before. The two original rules 7 and 8 remain separate producers.
    assert_eq!(
        producers.by_head.iter().collect::<Vec<_>>(),
        vec![&[0, 1][..], &[0][..], &[2, 3][..], &[][..]]
    );
    assert_eq!(
        producers.by_body.iter().collect::<Vec<_>>(),
        vec![
            &[1][..],
            &[2, 3][..],
            &[][..],
            &[][..],
            &[][..],
            &[][..],
            &[][..],
            &[][..],
            &[][..],
        ]
    );
}

#[test]
fn compact_adjacency_uses_less_retained_storage() {
    use crate::Node;

    // Sparse immutable incidence is the representation's intended population:
    // a ring of ordinary implications gives each atom two parents, one atom
    // node and one supporting producer, with many empty node-indexed rows.
    let atoms = 4096;
    let mut nodes: Vec<_> = (0..atoms).map(Node::atom).collect();
    nodes.extend((0..atoms).map(|atom| Node::implies(atom, (atom + 1) % atoms)));
    let theory = crate::Theory::new(
        atoms,
        crate::FormulaParts::new(nodes, vec![]).unwrap(),
        (atoms..2 * atoms).collect(),
        crate::AdmissionLimits::default(),
    )
    .unwrap();
    let index = super::Narrower::try_new(&theory).unwrap();
    let extracted = super::producers(
        &theory,
        super::RegionLimits::default(),
        &zetesis_algebra::Cancellation::default(),
    )
    .unwrap();
    let producers = extracted.producers.unwrap();
    let maps = [
        &index.parents,
        &index.atom_nodes,
        &index.atom_operands,
        &producers.by_head,
        &producers.by_body,
    ];
    let mut previous = 0_u128;
    let mut compact = 0_u128;
    let mut rows = 0;
    let mut entries = 0;
    for map in maps {
        // Recreate the previous representation's allocations with the same
        // rows, entry order and push growth policy. Measure actual capacities,
        // not only logical entry lengths or assumed allocator sizes.
        let mut nested = vec![Vec::new(); map.len()];
        for (row, values) in map.iter().enumerate() {
            for &value in values {
                nested[row].push(value);
            }
            assert_eq!(nested[row], values);
            entries += values.len();
        }
        rows += nested.len();
        previous += size_of::<Vec<Vec<usize>>>() as u128
            + nested.capacity() as u128 * size_of::<Vec<usize>>() as u128
            + nested
                .iter()
                .map(|row| row.capacity() as u128)
                .sum::<u128>()
                * size_of::<usize>() as u128;
        compact += map.retained_bytes();
    }
    assert!(compact < previous);
    // A receipt for the retained maps only: chain/rule/theory/Knowledge storage,
    // construction scratch, allocator bookkeeping and RSS are excluded.
    eprintln!(
        "adjacency rows={rows} entries={entries} nested_bytes={previous} \
         compact_bytes={compact} saved_bytes={}",
        previous - compact
    );
}

#[test]
fn retained_bytes_counts_all_masks() {
    // 130 atoms give three-word atom masks, and two chains one witness word.
    let knowledge = Knowledge::<zetesis_algebra::AnswerSetsSought> {
        class: std::marker::PhantomData,
        width: Width::Compact16(Known::empty(5, 2, Counters::zeros(130))),
    };
    let k = compact(&knowledge);
    let expected = size_of::<Knowledge>() as u128
        + (2 * 5usize.div_ceil(64) + 3 * 130usize.div_ceil(64) + 2usize.div_ceil(64)) as u128
            * size_of::<u64>() as u128
        + k.neutral_operands.allocated_bytes()
        + k.unknown.allocated_bytes();
    assert_eq!(knowledge.retained_bytes(), expected);
    assert_eq!(k.masks.slices()[4].len(), 3);
    assert_eq!(k.masks.slices()[5].len(), 1);
}

fn propagated_decisions_are_seen(frozen: bool) {
    use crate::{
        AdmissionLimits, EvaluationLimits, EvaluationWorkspace, Interpretation, Narrower, Node,
        PartialInterpretation, Theory,
    };
    use zetesis_algebra::Cancellation;

    let mut nodes: Vec<_> = (0..130).map(Node::atom).collect();
    nodes.extend([Node::or_pair([63, 64]), Node::implies(64, 129)]);
    let theory = Theory::new(
        130,
        crate::FormulaParts::new(nodes, vec![]).unwrap(),
        vec![130, 131],
        AdmissionLimits::default(),
    )
    .unwrap();
    let candidate_atoms = [0, 63, 64, 129];
    let candidate = Interpretation::new(&theory, candidate_atoms).unwrap();
    let cancellation = Cancellation::default();
    let mut workspace = EvaluationWorkspace::default();
    let evaluation = workspace
        .evaluate(&candidate, EvaluationLimits::default(), &cancellation)
        .result
        .unwrap();
    assert!(evaluation.is_model());
    let narrower = Narrower::new(&theory);
    let mut region = PartialInterpretation::new(130);
    if frozen {
        for atom in (0..130).filter(|atom| !candidate_atoms.contains(atom)) {
            assert!(region.assign(atom, false));
        }
    }
    assert!(region.assign(0, true));
    assert!(region.assign(128, false));
    let expected = if frozen {
        [u64::MAX, u64::MAX, 3]
    } else {
        [1 | (1 << 63), 1, 3]
    };
    if frozen {
        propagated_with_context(
            super::Context::from(crate::FrozenSubject::new(&theory, evaluation.truth())),
            &narrower,
            region,
            expected,
        );
    } else {
        propagated_with_context(
            super::Context::from(crate::OriginalSubject::new(&theory, None)),
            &narrower,
            region,
            expected,
        );
    }
}

fn propagated_with_context<C: super::ReadingClass>(
    context: super::Context<'_, C>,
    narrower: &crate::Narrower,
    mut region: crate::PartialInterpretation,
    expected: [u64; 3],
) {
    let mut knowledge = narrower.class_knowledge::<C>();
    let mut scratch = crate::NarrowingScratch::default();
    let mut close = |region: &mut crate::PartialInterpretation, knowledge: &mut Knowledge<C>| {
        narrow_context(
            narrower,
            context,
            region,
            knowledge,
            &mut scratch,
            crate::RegionLimits::default(),
            &zetesis_algebra::Cancellation::default(),
        )
        .result
        .unwrap()
    };
    assert_eq!(
        close(&mut region, &mut knowledge),
        crate::Narrowing::Fixed { changed: false }
    );
    let (mut child, _) = region.choose(63);
    assert_eq!(
        close(&mut child, &mut knowledge),
        crate::Narrowing::Fixed { changed: true }
    );
    // The final snapshot must include newly propagated 64 and 129, not just
    // the decisions supplied before this closure. Repeat propagation counts
    // alone cannot detect a stale snapshot because learning is idempotent.
    assert_eq!(*compact_mut(&mut knowledge).seen, expected);
}

#[test]
fn original_completed_knowledge_records_propagated_decisions() {
    propagated_decisions_are_seen(false);
}

#[test]
fn frozen_completed_knowledge_records_propagated_decisions() {
    propagated_decisions_are_seen(true);
}

/// What one occurrence in a chain that went from `written` members to `now`
/// adds to an atom's score, by the rule `preference` states: a quarter for
/// each member, down to 256 at sixteen members or more.
pub(in crate::regions) fn shortening(written: u32, now: u32) -> u64 {
    let weight = |members: u32| 4_u64.pow(20 - members.min(16));
    weight(now) - weight(written)
}

/// The region over four atoms that `code` spells in base three, one digit per
/// atom from the least significant: open, cut or held.
pub(super) fn partial_region(mut code: usize) -> crate::PartialInterpretation {
    let mut region = crate::PartialInterpretation::new(4);
    for atom in 0..4 {
        match code % 3 {
            1 => assert!(region.assign(atom, false)),
            2 => assert!(region.assign(atom, true)),
            _ => {}
        }
        code /= 3;
    }
    region
}

/// Exercise the one actual closure driver with an already typed test context.
fn narrow_context<C: super::ReadingClass>(
    index: &super::Narrower,
    context: super::Context<'_, C>,
    region: &mut crate::PartialInterpretation,
    knowledge: &mut Knowledge<C>,
    scratch: &mut crate::NarrowingScratch,
    limits: crate::RegionLimits,
    cancellation: &zetesis_algebra::Cancellation,
) -> crate::NarrowingAttempt {
    crate::test_support::stop_narrowing(&index.narrow_with(
        (context, super::SplitSelection::Choose),
        region,
        knowledge,
        scratch,
        &mut zetesis_algebra::Meter::local(limits.max_work),
        cancellation,
    ))
}

mod class_index;
