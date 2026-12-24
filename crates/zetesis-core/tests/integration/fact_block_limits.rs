//! A fact block's finish: its own byte limit bounds it, a refusal states the
//! owner's bytes, the owner's peak records it, it charges a permit for each
//! step and moved cell, and it gives back the room of rows found rather than
//! published.

use std::convert::Infallible;

use zetesis_core::catalog::Limits as TermLimits;
use zetesis_core::catalog::registry::{AtomRegistry, Failure, Limits, PreparedFacts};
use zetesis_core::catalog::{DeclaredPredicate, TermKey};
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

/// The arity of the block's predicate, `edge/2`.
const ARITY: usize = 2;
/// An arity at which the finish's greatest step is the discovery positions'
/// shrink: the positions and six columns give back more before the row
/// locators shrink than the locators' new buffer takes.
const WIDE: usize = 6;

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
/// discovery position it moves, one for the store's trim, one for each of
/// the store's buffers it visits (each argument column, the row locators and
/// the atom index's links), and one for each cell it moves in them. Each of
/// these buffers shrinks here, and holds a cell for each published row.
const FINISH_PERMITS: usize = 2 + DISTINCT + 1 + (ARITY + 2) * (1 + DISTINCT);

/// Caller work that never stops an operation.
const PERMIT: fn() -> Result<(), Infallible> = || Ok(());

/// An owner with `edge/arity` declared and the numbers below [`DISTINCT`]
/// committed.
struct Owner {
    registry: AtomRegistry,
    edge: DeclaredPredicate,
    numbers: Vec<TermKey>,
    arity: usize,
}

impl Owner {
    fn new(arity: usize) -> Self {
        let mut registry = AtomRegistry::new();
        let edge = registry
            .declare_predicate_with(&Predicate::new("edge", arity).unwrap(), AMPLE, PERMIT)
            .unwrap();
        let mut append = registry.appender();
        let numbers = (0..DISTINCT)
            .map(|n| {
                let number = Value::Number(i32::try_from(n).expect("a small number"));
                append
                    .import_term_with((&number).into(), TermLimits::default(), AMPLE, PERMIT)
                    .unwrap()
            })
            .collect();
        registry.commit_with(AMPLE, PERMIT).unwrap();
        Self {
            registry,
            edge,
            numbers,
            arity,
        }
    }

    /// A block of `edge/arity` prepared for `rows` rows and filled under
    /// `limits`: the rows `edge(n % distinct, 0, ..)` for each `n` below
    /// `rows`.
    fn block(&mut self, rows: usize, distinct: usize, limits: Limits) -> PreparedFacts {
        let (prefix, mut append) = self.registry.split();
        let read = prefix.read();
        let predicate = read.predicate(&self.edge).unwrap();
        let values = read.assignment();
        let facts = append
            .prepare_facts_with(predicate, rows, limits, PERMIT)
            .unwrap();
        for row in 0..rows {
            let terms: Vec<_> = (0..self.arity)
                .map(|column| if column == 0 { row % distinct } else { 0 })
                .map(|n| TemplateTerm::Constant(read.term(&self.numbers[n]).unwrap()))
                .collect();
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
        facts
    }
}

/// An owner with `edge/arity` and a block of it prepared and filled under
/// `limits`: the rows `edge(n, 0, ..)` for `n` below [`DISTINCT`], each
/// twice.
fn block(arity: usize, limits: Limits) -> (AtomRegistry, PreparedFacts) {
    let mut owner = Owner::new(arity);
    let facts = owner.block(ROWS, DISTINCT, limits);
    (owner.registry, facts)
}

/// The owner's bytes the block's finish must admit, when the owner holds
/// `held` bytes after the rows. The finish gives back half of each buffer
/// the block reserved: first the discovery positions, then, in the store,
/// each argument column, the row locators and the atom index's links. Each
/// buffer counts its old and new capacity together while it shrinks. For
/// `edge/2` the locators, the widest cells, set the greatest sum: `held`,
/// less the halves the positions and both columns gave back, plus the
/// locators' new buffer.
fn finish_peak(held: u128) -> u128 {
    held - (ARITY as u128 + 1) * HALF_CELLS * IDENTITY_BYTES + HALF_CELLS * LOCATOR_BYTES
}

/// The owner's bytes the discovery positions' shrink must admit, when the
/// owner holds `held` bytes after the rows: their new half beside the old.
fn positions_peak(held: u128) -> u128 {
    held + HALF_CELLS * IDENTITY_BYTES
}

/// The bytes the owner holds after the block's rows, under ample limits.
fn held_after_rows() -> u128 {
    block(ARITY, AMPLE).0.storage_bytes()
}

/// The ample limits with `max_bytes` in place of theirs.
fn with_max_bytes(max_bytes: u128) -> Limits {
    Limits { max_bytes, ..AMPLE }
}

#[test]
fn a_refused_trim_is_stated_in_owner_bytes() {
    let peak = finish_peak(held_after_rows());
    let short = with_max_bytes(peak - 1);
    let (mut owner, facts) = block(ARITY, short);
    let result = owner.appender().finish_facts_with(facts, short, PERMIT);
    assert!(
        matches!(result, Err(Failure::Bytes { required, limit })
            if required == peak && limit == peak - 1),
        "{result:?}"
    );
}

#[test]
fn a_finish_that_fits_its_limit_is_not_refused() {
    let (mut pilot, facts) = block(ARITY, AMPLE);
    let held = pilot.storage_bytes();
    pilot
        .appender()
        .finish_facts_with(facts, AMPLE, PERMIT)
        .unwrap();
    let exact = with_max_bytes(finish_peak(held));
    let (mut owner, facts) = block(ARITY, exact);
    assert_eq!(owner.storage_bytes(), held, "the same rows, the same bytes");
    let result = owner.appender().finish_facts_with(facts, exact, PERMIT);
    assert!(result.is_ok(), "{result:?}");
    // The finish gave back what it gives back under ample limits.
    assert_eq!(owner.storage_bytes(), pilot.storage_bytes());
}

#[test]
fn a_finish_is_bounded_by_its_own_limit() {
    // The rows run under ample limits; only the finish is short.
    let (mut owner, facts) = block(ARITY, AMPLE);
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
    let (mut owner, facts) = block(ARITY, AMPLE);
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
    let (mut owner, facts) = block(ARITY, AMPLE);
    let held = owner.storage_bytes();
    let short = with_max_bytes(finish_peak(held) - 1);
    let result = owner.appender().finish_facts_with(facts, short, PERMIT);
    assert!(matches!(result, Err(Failure::Bytes { .. })), "{result:?}");
    // The positions and both columns gave back their halves; the locators,
    // whose shrink was refused, and the links after them keep their room.
    assert_eq!(
        owner.storage_bytes(),
        held - (ARITY as u128 + 1) * HALF_CELLS * IDENTITY_BYTES
    );
}

#[test]
fn the_positions_shrink_is_admitted_with_its_overlap() {
    // The rows run under ample limits; the finish's first shrink, the
    // discovery positions', needs one byte more than its limit.
    let (mut owner, facts) = block(ARITY, AMPLE);
    let peak = positions_peak(owner.storage_bytes());
    let short = with_max_bytes(peak - 1);
    let result = owner.appender().finish_facts_with(facts, short, PERMIT);
    assert!(
        matches!(result, Err(Failure::Bytes { required, limit })
            if required == peak && limit == peak - 1),
        "{result:?}"
    );
}

#[test]
fn the_positions_shrink_is_counted_in_the_finish_peak() {
    let (mut owner, facts) = block(WIDE, AMPLE);
    let held = owner.storage_bytes();
    owner.restart_storage_peak();
    owner
        .appender()
        .finish_facts_with(facts, AMPLE, PERMIT)
        .unwrap();
    // Each store shrink holds less: the first column's holds `held` (the
    // positions gave back as much as the column's new half takes), and the
    // locators' holds `held` less the halves of the positions and the six
    // columns plus the locators' new half, 128 bytes less.
    assert_eq!(owner.storage_peak_bytes(), positions_peak(held));
}

#[test]
fn an_owner_beyond_the_finish_limit_is_refused_before_any_shrink() {
    // The rows run under ample limits; the owner holds one byte more than
    // the finish's limit before anything is given back.
    let (mut owner, facts) = block(ARITY, AMPLE);
    let held = owner.storage_bytes();
    let result = owner
        .appender()
        .finish_facts_with(facts, with_max_bytes(held - 1), PERMIT);
    assert!(
        matches!(result, Err(Failure::Bytes { required, limit })
            if required == held && limit == held - 1),
        "{result:?}"
    );
    // Neither the positions nor any buffer of the store gave back room.
    assert_eq!(owner.storage_bytes(), held);
}

#[test]
fn a_finish_with_nothing_to_give_back_needs_only_the_bytes_held() {
    // Room for four rows, three of them published: one-at-a-time growth
    // reaches four cells for either, so no buffer shrinks.
    let mut owner = Owner::new(ARITY);
    let facts = owner.block(4, 3, AMPLE);
    let held = owner.registry.storage_bytes();
    let result = owner
        .registry
        .appender()
        .finish_facts_with(facts, with_max_bytes(held), PERMIT);
    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn a_finish_with_nothing_to_give_back_records_only_the_bytes_held() {
    let mut owner = Owner::new(ARITY);
    let facts = owner.block(4, 3, AMPLE);
    let held = owner.registry.storage_bytes();
    owner.registry.restart_storage_peak();
    owner
        .registry
        .appender()
        .finish_facts_with(facts, AMPLE, PERMIT)
        .unwrap();
    assert_eq!(owner.registry.storage_peak_bytes(), held);
}

#[test]
fn an_owner_beyond_its_limit_is_refused_with_nothing_to_give_back() {
    // The block of the test above; the owner holds one byte more than the
    // finish's limit, and no buffer would shrink.
    let mut owner = Owner::new(ARITY);
    let facts = owner.block(4, 3, AMPLE);
    let held = owner.registry.storage_bytes();
    let short = with_max_bytes(held - 1);
    let result = owner
        .registry
        .appender()
        .finish_facts_with(facts, short, PERMIT);
    assert!(
        matches!(result, Err(Failure::Bytes { required, limit })
            if required == held && limit == held - 1),
        "{result:?}"
    );
}

#[test]
fn a_block_that_only_finds_rows_gives_back_all_it_reserved() {
    let mut owner = Owner::new(ARITY);
    let first = owner.block(ROWS, DISTINCT, AMPLE);
    owner
        .registry
        .appender()
        .finish_facts_with(first, AMPLE, PERMIT)
        .unwrap();
    let held = owner.registry.storage_bytes();
    // The same rows again: each is found, and none is published.
    let again = owner.block(ROWS, DISTINCT, AMPLE);
    assert!(owner.registry.storage_bytes() > held, "room is reserved");
    owner
        .registry
        .appender()
        .finish_facts_with(again, AMPLE, PERMIT)
        .unwrap();
    assert_eq!(owner.registry.storage_bytes(), held);
}

#[test]
fn a_finish_charges_a_permit_per_step_and_moved_cell() {
    let (mut owner, facts) = block(ARITY, AMPLE);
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
