//! A fact block's finish is bounded by its own byte limit, and a refusal
//! states the owner's bytes.

use std::convert::Infallible;

use zetesis_core::catalog::Limits as TermLimits;
use zetesis_core::catalog::registry::{AtomRegistry, Failure, Limits, PreparedFacts};
use zetesis_core::{PatternRef, Predicate, TemplateTerm, Value};

/// Room for every operation of the block.
const AMPLE: Limits = Limits {
    max_atoms: 128,
    max_bytes: 1 << 22,
};

/// The block's rows: each distinct row occurs twice.
const ROWS: usize = 48;
/// The block's distinct rows: each is published once and found once.
const DISTINCT: usize = 24;

/// Cells a buffer of the block gives back, and keeps: one-at-a-time growth
/// reaches 64 cells for the 48 rows reserved, and 32 for the 24 published.
const HALF_CELLS: u128 = 32;

/// The bytes of a cell of the discovery positions or of an argument column:
/// an atom's or a term's identity.
const IDENTITY_BYTES: u128 = size_of::<u32>() as u128;

/// The bytes of a cell of the row locators: a predicate's identity and two
/// positions.
const LOCATOR_BYTES: u128 = size_of::<(u32, usize, usize)>() as u128;

/// The permits the block's finish charges: two of its own, one for each
/// discovery position it moves, one for the store's trim, and, for each of
/// the store's buffers it shrinks (both argument columns, the row locators
/// and the atom index's links), one and one for each cell it moves. Every
/// one of these buffers holds a cell for each published row.
const FINISH_PERMITS: usize = 2 + DISTINCT + 1 + 4 * (1 + DISTINCT);

/// Caller work that never stops an operation.
const PERMIT: fn() -> Result<(), Infallible> = || Ok(());

/// An owner with `edge/2` and the numbers below [`DISTINCT`] committed, and
/// a block of `edge/2` prepared and filled under `limits`: the rows
/// `edge(n, 0)`, each twice.
fn block(limits: Limits) -> (AtomRegistry, PreparedFacts) {
    let mut owner = AtomRegistry::new();
    let edge = owner
        .declare_predicate_with(&Predicate::new("edge", 2).unwrap(), AMPLE, PERMIT)
        .unwrap();
    let mut append = owner.appender();
    let numbers: Vec<_> = (0..DISTINCT)
        .map(|n| {
            let number = Value::Number(i32::try_from(n).expect("a small number"));
            append
                .import_term_with((&number).into(), TermLimits::default(), AMPLE, PERMIT)
                .unwrap()
        })
        .collect();
    owner.commit_with(AMPLE, PERMIT).unwrap();
    let (prefix, mut append) = owner.split();
    let read = prefix.read();
    let predicate = read.predicate(&edge).unwrap();
    let values = read.assignment();
    let facts = append
        .prepare_facts_with(predicate, ROWS, limits, PERMIT)
        .unwrap();
    for row in 0..ROWS {
        let terms =
            [row % DISTINCT, 0].map(|n| TemplateTerm::Constant(read.term(&numbers[n]).unwrap()));
        let pattern = PatternRef::from_parts(predicate, &terms).unwrap();
        append
            .insert_fact_with(
                &facts,
                pattern,
                values.as_slice(),
                (TermLimits::default(), limits),
                PERMIT,
            )
            .unwrap();
    }
    (owner, facts)
}

/// The owner's bytes the block's finish must admit, when the owner holds
/// `held` bytes after the rows. The finish gives back half of each buffer
/// the block reserved: first the discovery positions, then, in the store,
/// each argument column, the row locators and the atom index's links. The
/// store counts each buffer it shrinks with its old and new capacity
/// together while it is replaced. The locators, the widest cells, set the
/// greatest sum: `held`, less the halves the positions and both columns
/// gave back, plus the locators' new buffer.
fn finish_peak(held: u128) -> u128 {
    held - 3 * HALF_CELLS * IDENTITY_BYTES + HALF_CELLS * LOCATOR_BYTES
}

/// The bytes the owner holds after the block's rows, under ample limits.
fn held_after_rows() -> u128 {
    block(AMPLE).0.storage_bytes()
}

/// The ample limits with `max_bytes` in place of theirs.
fn with_max_bytes(max_bytes: u128) -> Limits {
    Limits { max_bytes, ..AMPLE }
}

#[test]
fn a_refused_trim_is_stated_in_owner_bytes() {
    let peak = finish_peak(held_after_rows());
    let short = with_max_bytes(peak - 1);
    let (mut owner, facts) = block(short);
    let result = owner.appender().finish_facts_with(facts, short, PERMIT);
    assert!(
        matches!(result, Err(Failure::Bytes { required, limit })
            if required == peak && limit == peak - 1),
        "{result:?}"
    );
}

#[test]
fn a_finish_that_fits_its_limit_is_not_refused() {
    let (mut pilot, facts) = block(AMPLE);
    let held = pilot.storage_bytes();
    pilot
        .appender()
        .finish_facts_with(facts, AMPLE, PERMIT)
        .unwrap();
    let exact = with_max_bytes(finish_peak(held));
    let (mut owner, facts) = block(exact);
    assert_eq!(owner.storage_bytes(), held, "the same rows, the same bytes");
    let result = owner.appender().finish_facts_with(facts, exact, PERMIT);
    assert!(result.is_ok(), "{result:?}");
    // The finish gave back what it gives back under ample limits.
    assert_eq!(owner.storage_bytes(), pilot.storage_bytes());
}

#[test]
fn a_finish_is_bounded_by_its_own_limit() {
    // The rows run under ample limits; only the finish is short.
    let (mut owner, facts) = block(AMPLE);
    let peak = finish_peak(owner.storage_bytes());
    let short = with_max_bytes(peak - 1);
    let result = owner.appender().finish_facts_with(facts, short, PERMIT);
    assert!(
        matches!(result, Err(Failure::Bytes { required, limit })
            if required == peak && limit == peak - 1),
        "{result:?}"
    );
}

#[test]
fn a_finish_records_the_least_limit_that_admits_it() {
    let (mut owner, facts) = block(AMPLE);
    let peak = finish_peak(owner.storage_bytes());
    owner.restart_storage_peak();
    owner
        .appender()
        .finish_facts_with(facts, with_max_bytes(peak), PERMIT)
        .unwrap();
    // One byte less is refused: a_finish_is_bounded_by_its_own_limit.
    assert_eq!(owner.storage_peak_bytes(), peak);
}

#[test]
fn a_refused_finish_leaves_the_refused_buffer_reserved() {
    // The rows run under ample limits; the finish is refused at the
    // locators, the first shrink whose new buffer the limit cannot hold.
    let (mut owner, facts) = block(AMPLE);
    let held = owner.storage_bytes();
    let short = with_max_bytes(finish_peak(held) - 1);
    let result = owner.appender().finish_facts_with(facts, short, PERMIT);
    assert!(matches!(result, Err(Failure::Bytes { .. })), "{result:?}");
    // The positions and both columns gave back their halves; the locators,
    // whose shrink was refused, and the links after them keep their room.
    assert_eq!(
        owner.storage_bytes(),
        held - 3 * HALF_CELLS * IDENTITY_BYTES
    );
}

#[test]
fn an_owner_beyond_the_finish_limit_is_refused_before_the_trim() {
    // The rows run under ample limits. Zero is below even the owner's bytes
    // outside the store, for which no store ceiling leaves room: the finish
    // must refuse on the owner's own count.
    let (mut owner, facts) = block(AMPLE);
    // The discovery positions give back their half first.
    let held = owner.storage_bytes() - HALF_CELLS * IDENTITY_BYTES;
    let result = owner
        .appender()
        .finish_facts_with(facts, with_max_bytes(0), PERMIT);
    assert!(
        matches!(result, Err(Failure::Bytes { required, limit: 0 }) if required == held),
        "{result:?}"
    );
    // No buffer of the store gave back its room.
    assert_eq!(owner.storage_bytes(), held);
}

#[test]
fn a_finish_charges_a_permit_per_step_and_moved_cell() {
    let (mut owner, facts) = block(AMPLE);
    let mut permits = 0;
    let counted = || -> Result<(), Infallible> {
        permits += 1;
        Ok(())
    };
    owner
        .appender()
        .finish_facts_with(facts, AMPLE, counted)
        .unwrap();
    assert_eq!(permits, FINISH_PERMITS);
}
