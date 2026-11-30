//! Set-at-a-time binary Join for interned term bodies.
//!
//! Bodies that are positive atoms whose arguments are canonical catalog
//! terms (numbers or symbols), plus residual comparisons and simple bound
//! default-negation, and that connect by shared variables, are evaluated
//! with the columnar Join in `zetesis-algebra` instead of the row-at-a-time
//! cursor. Join keys are interned `TermId` words from the support snapshot.
//! Range-and-arithmetic rules stay on the Bind path, which is tried first.
//! Cross products, aggregates, non-canonical columns, and anything this
//! compiler cannot name are declined so the Join cursor keeps their
//! admission and work. Recursive predicates are admitted against the
//! current snapshot. Join methods still agree on a lex-TermId binding
//! table. Heads are emitted from pre-projected term columns, in
//! `TermRef` semantic order, so the catalog stays in a few ordered
//! stretches for model-construction `checked_sort`. Emit still charges
//! `Binding::set_term_with` as the Join cursor does when it binds a
//! support atom.

use std::cell::RefCell;
mod storage;
use storage::{Columns, Map, OwnedBindings, Resources, Vector};

use themelios_program::program::{DefaultNegation, Relation};
use zetesis_algebra::{Atoms, Bindings, JoinMethod, JoinStats, join};
use zetesis_core::TemplateTerm;
use zetesis_core::catalog::{CatalogRead, PredicateRef, TermKey, TermRef};

use crate::formula_binding::Binding;
use crate::formula_ir::{Expression, HeadIr, LiteralIr, Operation, RuleIr};
use crate::formula_support::{
    Computation, Context, Counters, GroundingWork, StorageLease, Support,
};
use crate::{FormulaFailure, FormulaLimits, ProgramSite};

/// Realized as a sorted merge. Hash join was measured earlier and is not
/// selected here; both methods agree on a lex-TermId binding table.
fn method() -> JoinMethod {
    JoinMethod::SortedMerge
}

/// Persistent interned snapshot columns and transferable term keys for one
/// support-completion run. See `grounding-joins/PRIOR-ART.md`: Soufflé, `FVLog`,
/// and the Vaelii redesign all keep ordinals with the relation and intern only
/// new rows. `TermRef` cannot be stored here, because `Support` is recreated
/// each round; `TermKey` is reborrowed through the current `CatalogRead`.
struct InternCache {
    keys: Map<i32, TermKey>,
    bodies: Map<usize, CachedBody>,
    /// Keys in `TermRef` order, grown by merging keys first seen at emit.
    sorted_keys: Vector<i32>,
    /// Dense ranks of `sorted_keys`. Relative order is `TermRef` order, so
    /// ranks over a superset of one visit's output keys still sort that
    /// visit correctly.
    rank: RankTable,
    header: Option<StorageLease>,
}

/// Rank of each interned key, indexed by the key's catalog position when
/// the positions are dense enough (four bytes per position), else hashed.
#[derive(Default)]
enum RankTable {
    #[default]
    Empty,
    Dense(Vector<u32>),
    Sparse(Map<i32, u32>),
}

impl RankTable {
    const ABSENT: u32 = u32::MAX;

    /// Build from keys in rank order. Dense when the largest position is
    /// at most four times the key count plus a small floor, so the vector
    /// never costs much more than the hash map it replaces.
    fn from_sorted(
        keys: &[i32],
        resources: &Resources<'_, '_, '_>,
    ) -> Result<Self, FormulaFailure> {
        if keys.is_empty() {
            return Ok(Self::Empty);
        }
        let mut max = 0;
        for &key in keys {
            resources.charge(1)?;
            max = max.max(key_index(key));
        }
        if max <= keys.len().saturating_mul(4).saturating_add(4096) {
            let mut dense = Vector::default();
            dense.resize(max + 1, Self::ABSENT, resources)?;
            for (rank, &key) in keys.iter().enumerate() {
                resources.charge(1)?;
                dense[key_index(key)] = u32::try_from(rank).expect("intern-cache rank fits in u32");
            }
            Ok(Self::Dense(dense))
        } else {
            let mut sparse = Map::default();
            for (rank, &key) in keys.iter().enumerate() {
                sparse.insert(
                    key,
                    u32::try_from(rank).expect("intern-cache rank fits in u32"),
                    resources,
                )?;
            }
            Ok(Self::Sparse(sparse))
        }
    }

    fn get(&self, key: i32) -> Option<u32> {
        match self {
            Self::Empty => None,
            Self::Dense(dense) => dense
                .get(key_index(key))
                .copied()
                .filter(|&rank| rank != Self::ABSENT),
            Self::Sparse(sparse) => sparse.values.get(&key).copied(),
        }
    }

    fn contains(&self, key: i32) -> bool {
        self.get(key).is_some()
    }
}

/// The catalog position a join key carries (see `term_key`).
fn key_index(key: i32) -> usize {
    u32::from_ne_bytes(key.to_ne_bytes()) as usize
}

#[derive(Default)]
struct CachedBody {
    rows: usize,
    columns: Columns,
}

struct BodyLoan {
    body: CachedBody,
    header: StorageLease,
}

impl InternCache {
    fn new() -> Self {
        Self {
            keys: Map::default(),
            bodies: Map::default(),
            sorted_keys: Vector::default(),
            rank: RankTable::Empty,
            header: None,
        }
    }
    fn admit(&mut self, resources: &Resources<'_, '_, '_>) -> Result<(), FormulaFailure> {
        if let Some(header) = &self.header {
            resources
                .computation
                .allowance(header, resources.limits, resources.location)?;
        } else {
            self.header = Some(resources.header(size_of::<Self>())?);
        }
        Ok(())
    }
}

thread_local! {
    static INTERN: RefCell<InternCache> = RefCell::new(InternCache::new());
}

/// Clear the support-run intern cache and release its memory. Installed
/// around `complete_with_executor` so a later program in the same thread
/// cannot reborrow a foreign `TermKey`, and so the snapshot columns are not
/// held by the thread through search.
pub(crate) fn reset_intern_cache() {
    INTERN.with(|cell| *cell.borrow_mut() = InternCache::new());
}

/// Reset on construction and on drop so both early returns and panics leave
/// a clean cache.
pub(crate) struct InternCacheGuard;

impl InternCacheGuard {
    pub(crate) fn new() -> Self {
        reset_intern_cache();
        Self
    }
}

impl Drop for InternCacheGuard {
    fn drop(&mut self) {
        reset_intern_cache();
    }
}

/// True when a normal head also occurs as a positive body atom, so this
/// is a recursive producer. Fact-only one-shot joins stay on the expanding
/// Join generators, which own the parallel dispatch contract.
pub(crate) fn body_repeats_head(rule: &RuleIr, support: &Support<'_>) -> bool {
    let HeadIr::Normal(Some(head)) = &rule.head else {
        return false;
    };
    let Some(view) = support.components() else {
        return false;
    };
    let Some(pattern) = head.resolve(view) else {
        return false;
    };
    let predicate = pattern.predicate();
    rule.body.iter().any(|literal| match literal {
        LiteralIr::Atom(DefaultNegation::None, atom) => atom
            .resolve(view)
            .is_some_and(|atom| atom.predicate() == predicate),
        _ => false,
    })
}

/// Columnar bindings together with the interned terms their keys denote.
pub(crate) struct Evaluated<'a> {
    /// Projected body variables, keyed by interned catalog identity.
    pub(crate) bindings: OwnedBindings,
    terms: TermMap<'a>,
}

impl Evaluated<'_> {
    /// Assign one output row through `set_term_with`, charging work as the
    /// Join cursor does when it binds a support atom.
    pub(crate) fn bind_row(
        &self,
        (computation, limits, counters, location): (
            &mut Computation<'_, '_>,
            &FormulaLimits,
            &mut Counters,
            ProgramSite,
        ),
        assignment: &mut Binding<'static>,
        row: usize,
        buffer: &mut [i32],
    ) -> Result<(), FormulaFailure> {
        let resources = Resources::new(computation, limits, counters, location);
        self.bindings.row_into(row, buffer);
        for (slot, &key) in buffer.iter().enumerate() {
            let term = self
                .terms
                .get(key, &resources)?
                .expect("join keys are interned from the snapshot");
            assignment.set_term_with(slot, term, resources.computation.read(), location, || {
                resources.charge(1)
            })?;
        }
        Ok(())
    }

    /// Row indices of the binding table in semantic head order.
    ///
    /// The algebra Join sorts by interned identity, which is not term
    /// order. Inserting heads in `TermRef` comparison order keeps each
    /// recursive stretch nearly sorted, so `ModelOrder::prepare_with`
    /// does far fewer checked comparisons. Ties break by the original
    /// row index so the order is deterministic at every thread count.
    ///
    /// Ranks are maintained incrementally in the support-run intern cache
    /// (only new keys are TermRef-sorted and merged). The decorated row
    /// keys are then radix-sorted as integers.
    pub(crate) fn emission_order(
        &self,
        rule: &RuleIr,
        support: &Support<'_>,
        computation: &Computation<'_, '_>,
        limits: &FormulaLimits,
        counters: &mut Counters,
    ) -> Result<Vector<usize>, FormulaFailure> {
        let resources = Resources::new(computation, limits, counters, rule.location);
        let mut rows = Vector::new(&resources)?;
        rows.reserve(self.bindings.len(), &resources)?;
        for row in self.bindings.row_range() {
            rows.push(row, &resources)?;
        }
        let HeadIr::Normal(Some(head)) = &rule.head else {
            return Ok(rows);
        };
        let Some(view) = support.components() else {
            return Ok(rows);
        };
        let Some(pattern) = head.resolve(view) else {
            return Ok(rows);
        };
        let width = self.bindings.width();
        let mut columns = Vector::new(&resources)?;
        for index in 0..pattern.predicate().arity() {
            resources.charge(1)?;
            match pattern.terms().at(index) {
                Some(TemplateTerm::Variable(slot)) if slot < width => {
                    columns.push(self.bindings.column(slot), &resources)?;
                }
                Some(TemplateTerm::Constant(_)) => {}
                _ => return Ok(rows),
            }
        }
        let ranks =
            self.terms
                .ranks_incremental(columns.iter().copied(), rows.len(), &resources)?;
        let rank = |key| {
            ranks
                .table
                .get(key)
                .expect("join keys are interned from the snapshot")
        };
        let arity = columns.len();
        if arity > MAX_HEAD || u32::try_from(rows.len()).is_err() {
            let mut scratch = Vector::new(&resources)?;
            scratch.resize(rows.len(), 0, &resources)?;
            zetesis_core::checked_sort::sort(
                &mut rows,
                &mut scratch,
                |cells, left, right, permit| {
                    for column in columns.iter() {
                        permit()?;
                        let ordering = rank(column[cells[left]]).cmp(&rank(column[cells[right]]));
                        if !ordering.is_eq() {
                            return Ok(ordering);
                        }
                    }
                    permit()?;
                    Ok(cells[left].cmp(&cells[right]))
                },
                &mut || resources.charge(1),
            )?;
            return Ok(rows);
        }
        let mut keys = Vector::new(&resources)?;
        for &row in rows.iter() {
            for column in columns.iter() {
                resources.charge(1)?;
                keys.push(rank(column[row]), &resources)?;
            }
        }
        let order = radix_sort_keys(&keys, arity, ranks.sorted_len, rows.len(), &resources)?;
        let mut sorted = Vector::new(&resources)?;
        sorted.reserve(order.len(), &resources)?;
        for &position in order.iter() {
            sorted.push(rows[position as usize], &resources)?;
        }
        Ok(sorted)
    }
}

/// Evaluate `rule` to columnar bindings, or `Ok(None)` when declined.
pub(crate) fn evaluate<'a>(
    rule: &'a RuleIr,
    support: &'a Support<'_>,
    context: Context<'_, &Computation<'_, '_>>,
    allow_negation: bool,
    pending: &[usize],
) -> Result<Option<Evaluated<'a>>, FormulaFailure> {
    let Context {
        computation,
        work:
            GroundingWork {
                limits,
                counters,
                location,
            },
    } = context;
    let resources = Resources::new(computation, limits, counters, location);
    let Some(plan) = plan(rule, support, &resources)? else {
        return Ok(None);
    };

    // `allow_negation` is computed by the hook from decided() plus the
    // defining component's reached (N1) or settled (N2) stage. Without
    // that gate, an empty snapshot is not evidence of completeness.
    if !plan.negated.is_empty() && !allow_negation {
        return Ok(None);
    }
    let mut account = |amount: u64| resources.charge(amount);
    let mut terms = TermMap::for_support(support, &resources)?;
    let deltas = delta_atoms(rule, support, &plan.atoms, &resources)?;
    let Some(projected) = semi_naive(
        &plan,
        &deltas,
        support,
        &mut terms,
        &mut account,
        &resources,
    )?
    else {
        return Ok(None);
    };
    let Some(filtered) = apply_residuals(
        &projected,
        &plan,
        support,
        &mut terms,
        pending,
        &mut account,
        &resources,
    )?
    else {
        return Ok(None);
    };
    #[cfg(test)]
    TEST_EVALUATIONS.with(|count| count.set(count.get() + 1));
    Ok(Some(Evaluated {
        bindings: filtered,
        terms,
    }))
}

/// Columns `from_row..until_row` of `predicate`'s snapshot as interned keys.
///
/// The support-run cache holds one interned copy of each body relation. It
/// is moved out, extended with the rows added since the last visit, sliced,
/// and moved back, so no visit clones the whole relation.
fn load_slice<'a>(
    support: &'a Support<'_>,
    predicate: PredicateRef<'_>,
    arity: usize,
    terms: &mut TermMap<'a>,
    from_row: usize,
    until_row: Option<usize>,
    resources: &Resources<'_, '_, '_>,
) -> Result<Option<Columns>, FormulaFailure> {
    let count = support.row_count(predicate);
    let position = predicate.canonical_position();
    // The map retains its entry capacity while this separate stack owner lends
    // the body. Column payload leases move with the body, including on refusal.
    let header = resources.header(size_of::<BodyLoan>())?;
    resources.charge(1)?;
    let cached = position
        .and_then(|position| INTERN.with(|cell| cell.borrow_mut().bodies.values.remove(&position)));
    let mut loan = BodyLoan {
        body: cached.unwrap_or_default(),
        header,
    };
    if loan.body.rows > count || loan.body.columns.len() != arity {
        loan.body = CachedBody::default();
    }
    while loan.body.columns.len() < arity {
        loan.body.columns.push_empty(resources)?;
    }
    let from = loan.body.rows;
    for row in support.rows_from(predicate, from) {
        for column in 0..arity {
            let Some(term) = row.value(column) else {
                return Ok(None);
            };
            let Some(key) = terms.insert(term, resources)? else {
                return Ok(None);
            };
            loan.body.columns.push_cell(column, key, resources)?;
        }
    }
    if loan
        .body
        .columns
        .iter()
        .any(|column| column.len() != loan.body.columns[0].len())
    {
        return Ok(None);
    }
    loan.body.rows = loan.body.columns.first().map_or(0, Vec::len);
    let slice = slice_raw(&loan.body.columns, from_row, until_row, resources)?;
    if let Some(position) = position {
        let BodyLoan { body, header } = loan;
        INTERN.with(|cell| cell.borrow_mut().bodies.insert(position, body, resources))?;
        drop(header);
    }
    Ok(Some(slice))
}

fn slice_raw(
    columns: &[Vec<i32>],
    from: usize,
    until: Option<usize>,
    resources: &Resources<'_, '_, '_>,
) -> Result<Columns, FormulaFailure> {
    let len = columns.first().map_or(0, Vec::len);
    let until = until.unwrap_or(len).min(len);
    let from = from.min(until);
    let mut slice = Columns::new(resources)?;
    for column in columns {
        slice.copy_column(&column[from..until], resources)?;
    }
    Ok(slice)
}

fn semi_naive<'a>(
    plan: &Plan<'a>,
    deltas: &[usize],
    support: &'a Support<'_>,
    terms: &mut TermMap<'a>,
    account: &mut impl FnMut(u64) -> Result<(), FormulaFailure>,
    resources: &Resources<'_, '_, '_>,
) -> Result<Option<OwnedBindings>, FormulaFailure> {
    let mut bounds_list = delta_bounds(&plan.atoms, support, deltas, resources)?;
    if bounds_list.is_empty() {
        if !deltas.is_empty() {
            let mut empty = Columns::new(resources)?;
            for _ in 0..plan.width {
                empty.push_empty(resources)?;
            }
            return empty.bindings(resources);
        }
        let mut bounds = Vector::new(resources)?;
        bounds.resize(plan.atoms.len(), (0, None), resources)?;
        bounds_list.reserve(1, resources)?;
        bounds_list.push(bounds.embedded(resources.location)?, resources)?;
    }
    let mut rows = Columns::new(resources)?;
    for bounds in bounds_list.iter() {
        let Some((table, slots)) =
            join_atoms(&plan.atoms, bounds, support, terms, account, resources)?
        else {
            return Ok(None);
        };
        let Some(projected) = project_slots(&table, &slots, plan.width, account, resources)? else {
            return Ok(None);
        };
        for row in projected.row_range() {
            rows.push_empty(resources)?;
            let index = rows.len() - 1;
            rows.reserve_column(index, projected.width(), resources)?;
            for column in 0..projected.width() {
                rows.push_cell(index, projected.column(column)[row], resources)?;
            }
        }
    }
    let mut columns = Columns::new(resources)?;
    for _ in 0..plan.width {
        columns.push_empty(resources)?;
    }
    for row in rows.iter() {
        account(1)?;
        for (column, &value) in row.iter().enumerate() {
            columns.push_cell(column, value, resources)?;
        }
    }
    columns.bindings(resources)
}

fn recursive_atoms(
    rule: &RuleIr,
    support: &Support<'_>,
    atoms: &[PlannedAtom<'_>],
    resources: &Resources<'_, '_, '_>,
) -> Result<Vector<usize>, FormulaFailure> {
    let mut recursive = Vector::new(resources)?;
    let HeadIr::Normal(Some(head)) = &rule.head else {
        return Ok(recursive);
    };
    let Some(view) = support.components() else {
        return Ok(recursive);
    };
    let Some(pattern) = head.resolve(view) else {
        return Ok(recursive);
    };
    let predicate = pattern.predicate();
    for (index, atom) in atoms.iter().enumerate() {
        resources.charge(1)?;
        if atom.predicate == predicate {
            recursive.push(index, resources)?;
        }
    }
    Ok(recursive)
}

/// Same recursive-or-grown occurrence set and original occurrence order.
fn delta_atoms(
    rule: &RuleIr,
    support: &Support<'_>,
    atoms: &[PlannedAtom<'_>],
    resources: &Resources<'_, '_, '_>,
) -> Result<Vector<usize>, FormulaFailure> {
    let recursive = recursive_atoms(rule, support, atoms, resources)?;
    let mut deltas = Vector::new(resources)?;
    for (index, atom) in atoms.iter().enumerate() {
        resources.charge(1)?;
        if recursive.contains(&index)
            || support.old_rows(atom.predicate) < support.row_count(atom.predicate)
        {
            deltas.push(index, resources)?;
        }
    }
    Ok(deltas)
}

type RowBounds = (usize, Option<usize>);
type DeltaBounds = Vector<Vector<RowBounds>>;

fn delta_bounds(
    atoms: &[PlannedAtom<'_>],
    support: &Support<'_>,
    deltas: &[usize],
    resources: &Resources<'_, '_, '_>,
) -> Result<DeltaBounds, FormulaFailure> {
    let mut parts = Vector::new(resources)?;
    for (k, &index) in deltas.iter().enumerate() {
        resources.charge(1)?;
        let old = support.old_rows(atoms[index].predicate);
        let count = support.row_count(atoms[index].predicate);
        if old >= count {
            continue;
        }
        let mut bounds = Vector::new(resources)?;
        bounds.resize(atoms.len(), (0, None), resources)?;
        for &previous in deltas.iter().take(k) {
            resources.charge(1)?;
            bounds[previous] = (0, Some(support.old_rows(atoms[previous].predicate)));
        }
        resources.charge(1)?;
        bounds[index] = (old, None);
        parts.reserve(1, resources)?;
        parts.push(bounds.embedded(resources.location)?, resources)?;
    }
    Ok(parts)
}

fn join_atoms<'a>(
    atoms: &[PlannedAtom<'a>],
    bounds: &[(usize, Option<usize>)],
    support: &'a Support<'_>,
    terms: &mut TermMap<'a>,
    account: &mut impl FnMut(u64) -> Result<(), FormulaFailure>,
    resources: &Resources<'_, '_, '_>,
) -> Result<Option<(Atoms, Vector<usize>)>, FormulaFailure> {
    let mut current: Option<(Atoms, Vector<usize>)> = None;
    for (atom, &(from_row, until_row)) in atoms.iter().zip(bounds) {
        let Some(table) = term_table(
            support,
            atom.predicate,
            (from_row, until_row),
            atom.arity,
            terms,
            account,
            resources,
        )?
        else {
            return Ok(None);
        };
        current = Some(match current {
            None => {
                let mut slots = Vector::new(resources)?;
                slots.copy_from_slice(&atom.slots, resources)?;
                (table, slots)
            }
            Some((left, left_slots)) => {
                let Some((left_keys, right_keys)) =
                    key_columns(&left_slots, &atom.slots, resources)?
                else {
                    return Ok(None);
                };
                let mut stats = JoinStats::default();
                let Ok(joined) = join(
                    &left,
                    &table,
                    &left_keys,
                    &right_keys,
                    method(),
                    account,
                    &mut stats,
                )?
                else {
                    return Ok(None);
                };
                let mut slots = Vector::new(resources)?;
                slots.copy_from_slice(&left_slots, resources)?;
                slots.copy_from_slice(&atom.slots, resources)?;
                (bindings_to_atoms(&joined, account, resources)?, slots)
            }
        });
    }
    Ok(current)
}

/// Interned catalog identities used as join keys, with a resolver for emit
/// and for ordered residual comparisons (identity order is not term order).
///
/// `resolved` holds `TermRef`s for this visit only. Keys that were interned
/// in an earlier visit of the same support run are reborrowed lazily through
/// `CatalogRead::term` from the transferable `TermKey` cache, so prepare does
/// not reconstruct payloads for the whole snapshot.
struct TermMap<'a> {
    witness: Option<TermRef<'a>>,
    read: Option<CatalogRead<'a>>,
    resolved: RefCell<Map<i32, TermRef<'a>>>,
    _header: StorageLease,
}

impl<'a> TermMap<'a> {
    fn for_support(
        support: &'a Support<'_>,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<Self, FormulaFailure> {
        INTERN.with(|cell| cell.borrow_mut().admit(resources))?;
        Ok(Self {
            witness: None,
            read: support.catalog_read(),
            resolved: RefCell::new(Map::default()),
            _header: resources.header(size_of::<Self>())?,
        })
    }

    fn insert(
        &mut self,
        term: TermRef<'a>,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<Option<i32>, FormulaFailure> {
        let Some(key) = term_key(term) else {
            return Ok(None);
        };
        if let Some(witness) = self.witness {
            if witness.same_vocabulary(term) != Some(true) {
                return Ok(None);
            }
        } else {
            self.witness = Some(term);
        }
        self.resolved.get_mut().insert(key, term, resources)?;
        if let Some(read) = self.read {
            if let Ok(tk) = read.term_key(term) {
                INTERN.with(|cell| cell.borrow_mut().keys.insert(key, tk, resources))?;
            } else {
                reset_intern_cache();
                INTERN.with(|cell| cell.borrow_mut().admit(resources))?;
                if let Ok(tk) = read.term_key(term) {
                    INTERN.with(|cell| cell.borrow_mut().keys.insert(key, tk, resources))?;
                }
            }
        }
        Ok(Some(key))
    }

    fn get(
        &self,
        key: i32,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<Option<TermRef<'a>>, FormulaFailure> {
        resources.charge(1)?;
        if let Some(term) = self.resolved.borrow().values.get(&key).copied() {
            return Ok(Some(term));
        }
        let Some(term) = self.reborrow(key) else {
            return Ok(None);
        };
        self.resolved.borrow_mut().insert(key, term, resources)?;
        Ok(Some(term))
    }

    fn reborrow(&self, key: i32) -> Option<TermRef<'a>> {
        let read = self.read?;
        INTERN.with(|cell| read.term(cell.borrow().keys.values.get(&key)?).ok())
    }

    fn compare_keys(
        &self,
        left: i32,
        right: i32,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<std::cmp::Ordering, FormulaFailure> {
        let order = match (self.get(left, resources)?, self.get(right, resources)?) {
            (Some(left), Some(right)) => left.compare_ref_with(right, || resources.charge(1))?,
            (left, right) => {
                resources.charge(1)?;
                left.cmp(&right)
            }
        };
        if order.is_eq() {
            resources.charge(1)?;
            Ok(left.cmp(&right))
        } else {
            Ok(order)
        }
    }

    fn sorted_keys(
        &self,
        keys: &Vector<i32>,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<Vector<i32>, FormulaFailure> {
        let mut order = Vector::new(resources)?;
        order.reserve(keys.len(), resources)?;
        for position in 0..keys.len() {
            order.push(position, resources)?;
        }
        let mut scratch = Vector::new(resources)?;
        scratch.resize(keys.len(), 0, resources)?;
        zetesis_core::checked_sort::sort(
            &mut order,
            &mut scratch,
            |cells, left, right, _| {
                self.compare_keys(keys[cells[left]], keys[cells[right]], resources)
            },
            &mut || resources.charge(1),
        )?;
        let mut sorted = Vector::new(resources)?;
        sorted.reserve(keys.len(), resources)?;
        for &position in order.iter() {
            sorted.push(keys[position], resources)?;
        }
        Ok(sorted)
    }

    fn ranks_incremental<'c>(
        &self,
        columns: impl Iterator<Item = &'c [i32]>,
        rows: usize,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<Ranks, FormulaFailure> {
        let header = resources.header(size_of::<Ranks>())?;
        let (sorted_keys, table) = INTERN.with(|cell| {
            let mut intern = cell.borrow_mut();
            (
                std::mem::take(&mut intern.sorted_keys),
                std::mem::take(&mut intern.rank),
            )
        });
        let mut ranks = Ranks {
            sorted_len: sorted_keys.len(),
            sorted_keys,
            table,
            valid: true,
            _header: header,
        };
        let mut fresh = Vector::new(resources)?;
        let mut seen = Map::new(resources)?;
        for column in columns {
            for &key in &column[..rows.min(column.len())] {
                resources.charge(1)?;
                if !ranks.table.contains(key) && seen.insert(key, (), resources)?.is_none() {
                    fresh.push(key, resources)?;
                }
            }
        }
        if fresh.is_empty() {
            return Ok(ranks);
        }
        ranks.valid = false;
        ranks.table = RankTable::Empty;
        let fresh = self.sorted_keys(&fresh, resources)?;
        let mut merged = Vector::new(resources)?;
        merged.reserve(ranks.sorted_keys.len() + fresh.len(), resources)?;
        let (mut old, mut new) = (0, 0);
        while old < ranks.sorted_keys.len() && new < fresh.len() {
            if self
                .compare_keys(ranks.sorted_keys[old], fresh[new], resources)?
                .is_gt()
            {
                merged.push(fresh[new], resources)?;
                new += 1;
            } else {
                merged.push(ranks.sorted_keys[old], resources)?;
                old += 1;
            }
        }
        merged.copy_from_slice(&ranks.sorted_keys[old..], resources)?;
        merged.copy_from_slice(&fresh[new..], resources)?;
        ranks.sorted_keys = merged.embedded(resources.location)?;
        ranks.sorted_len = ranks.sorted_keys.len();
        ranks.table = RankTable::from_sorted(&ranks.sorted_keys, resources)?;
        ranks.valid = true;
        Ok(ranks)
    }
}

/// Payload leases follow this loan; the cache still owns its empty headers.
/// An interrupted rebuild never returns a mismatched key/rank cache.
struct Ranks {
    sorted_keys: Vector<i32>,
    sorted_len: usize,
    table: RankTable,
    valid: bool,
    _header: StorageLease,
}
impl Drop for Ranks {
    fn drop(&mut self) {
        if !self.valid {
            return;
        }
        let sorted_keys = std::mem::take(&mut self.sorted_keys);
        let table = std::mem::take(&mut self.table);
        let _ = INTERN.try_with(|cell| {
            if let Ok(mut intern) = cell.try_borrow_mut() {
                intern.sorted_keys = sorted_keys;
                intern.rank = table;
            }
        });
    }
}

/// Bit-preserving identity of a canonical catalog term. Ids above
/// `i32::MAX` stay distinct so a merge join still groups equal keys.
fn term_key(term: TermRef<'_>) -> Option<i32> {
    let position = term.canonical_position()?;
    let word = u32::try_from(position).ok()?;
    Some(i32::from_ne_bytes(word.to_ne_bytes()))
}

const MAX_HEAD: usize = 8;

/// Stable LSD radix sort of row positions by their `arity` rank lanes
/// (`keys` is row-major, `arity` ranks per row). Positions start in row
/// order, so ties keep the original row order, matching `sort_unstable`
/// on `(ranks, row)`. Only the bytes that ranks below `bound` can use are
/// sorted. The row count stays explicit because constant-only heads have
/// zero rank lanes but still have one head emission per joined body row.
fn radix_sort_keys(
    keys: &[u32],
    arity: usize,
    bound: usize,
    len: usize,
    resources: &Resources<'_, '_, '_>,
) -> Result<Vector<u32>, FormulaFailure> {
    debug_assert_eq!(len.checked_mul(arity), Some(keys.len()));
    let mut order = Vector::new(resources)?;
    order.reserve(len, resources)?;
    for position in 0..len {
        order.push(
            u32::try_from(position).expect("checked by caller"),
            resources,
        )?;
    }
    if len <= 1 || arity == 0 {
        return Ok(order);
    }
    let bytes = (usize::BITS - bound.saturating_sub(1).leading_zeros()).div_ceil(8);
    let mut scratch = Vector::new(resources)?;
    scratch.resize(len, 0, resources)?;
    let _counts = if bytes > 0 {
        Some(resources.header(size_of::<[usize; 256]>())?)
    } else {
        None
    };
    for lane in (0..arity).rev() {
        for pass in 0..bytes {
            let shift = pass * 8;
            let digit =
                |position: u32| ((keys[position as usize * arity + lane] >> shift) & 0xff) as usize;
            resources.group(256)?;
            let mut counts = [0usize; 256];
            for &position in order.iter() {
                resources.charge(1)?;
                counts[digit(position)] += 1;
            }
            let mut sum = 0;
            for count in &mut counts {
                resources.charge(1)?;
                let next = sum + *count;
                *count = sum;
                sum = next;
            }
            for &position in order.iter() {
                resources.charge(1)?;
                let bucket = digit(position);
                scratch[counts[bucket]] = position;
                counts[bucket] += 1;
            }
            std::mem::swap(&mut order, &mut scratch);
        }
    }
    Ok(order)
}

struct Plan<'a> {
    width: usize,
    atoms: Vector<PlannedAtom<'a>>,
    compares: Vector<Compare>,
    negated: Vector<Negated<'a>>,
    _header: StorageLease,
}
struct PlannedAtom<'a> {
    predicate: PredicateRef<'a>,
    arity: usize,
    slots: Vector<usize>,
}
struct Compare {
    left: usize,
    right: usize,
    relation: Relation,
}
struct Negated<'a> {
    occurrence: usize,
    predicate: PredicateRef<'a>,
    slots: Vector<usize>,
}

fn plan<'a>(
    rule: &'a RuleIr,
    support: &'a Support<'_>,
    resources: &Resources<'_, '_, '_>,
) -> Result<Option<Plan<'a>>, FormulaFailure> {
    if !matches!(rule.head, HeadIr::Normal(Some(_))) {
        return Ok(None);
    }
    let Some(view) = support.components() else {
        return Ok(None);
    };
    let mut plan = Plan {
        width: rule.body_variables,
        atoms: Vector::default(),
        compares: Vector::default(),
        negated: Vector::default(),
        _header: resources.header(size_of::<Plan<'_>>())?,
    };
    for (occurrence, literal) in rule.body.iter().enumerate() {
        resources.charge(1)?;
        match literal {
            LiteralIr::Atom(DefaultNegation::None, pattern) => {
                let Some(pattern) = pattern.resolve(view) else {
                    return Ok(None);
                };
                if pattern.predicate().arity() == 0 {
                    return Ok(None);
                }
                plan.atoms.push(
                    PlannedAtom {
                        predicate: pattern.predicate(),
                        arity: pattern.predicate().arity(),
                        slots: Vector::default(),
                    },
                    resources,
                )?;
                let atom = plan.atoms.last_mut().expect("appended");
                for index in 0..pattern.predicate().arity() {
                    resources.charge(1)?;
                    let Some(TemplateTerm::Variable(slot)) = pattern.terms().at(index) else {
                        return Ok(None);
                    };
                    atom.slots.push(slot, resources)?;
                }
                if repeated_slot(&atom.slots, resources)? {
                    return Ok(None);
                }
            }
            LiteralIr::Atom(DefaultNegation::Not, pattern) => {
                let Some(pattern) = pattern.resolve(view) else {
                    return Ok(None);
                };
                plan.negated.push(
                    Negated {
                        occurrence,
                        predicate: pattern.predicate(),
                        slots: Vector::default(),
                    },
                    resources,
                )?;
                let atom = plan.negated.last_mut().expect("appended");
                for index in 0..pattern.predicate().arity() {
                    resources.charge(1)?;
                    let Some(TemplateTerm::Variable(slot)) = pattern.terms().at(index) else {
                        return Ok(None);
                    };
                    atom.slots.push(slot, resources)?;
                }
            }
            LiteralIr::Compare(comparison) => {
                let (Some(left), Some(right)) = (slot(comparison.left()), slot(comparison.right()))
                else {
                    return Ok(None);
                };
                plan.compares.push(
                    Compare {
                        left,
                        right,
                        relation: comparison.relation(),
                    },
                    resources,
                )?;
            }
            LiteralIr::Atom(..)
            | LiteralIr::PatternAtom(_)
            | LiteralIr::AnonymousAtom(..)
            | LiteralIr::ArgumentCheck(_)
            | LiteralIr::TupleCompare(..)
            | LiteralIr::Guard(_)
            | LiteralIr::HeadGuard(_)
            | LiteralIr::Conditional(_)
            | LiteralIr::Aggregate(_)
            | LiteralIr::Bind { .. }
            | LiteralIr::Range { .. } => return Ok(None),
        }
    }
    finish_plan(plan, resources)
}

fn finish_plan<'a>(
    mut plan: Plan<'a>,
    resources: &Resources<'_, '_, '_>,
) -> Result<Option<Plan<'a>>, FormulaFailure> {
    if plan.atoms.len() < 2 {
        return Ok(None);
    }
    // One deterministic connected-order pass replaces the old duplicate pass
    // and clone. Borrowed slot membership needs no unfallible tree allocation.
    let Some(atoms) = order_connected(std::mem::take(&mut plan.atoms), resources)? else {
        return Ok(None);
    };
    plan.atoms = atoms.embedded(resources.location)?;
    if !residuals_are_bound(&plan.atoms, &plan.compares, &plan.negated, resources)? {
        return Ok(None);
    }
    Ok(Some(plan))
}

fn repeated_slot(
    slots: &[usize],
    resources: &Resources<'_, '_, '_>,
) -> Result<bool, FormulaFailure> {
    for (index, slot) in slots.iter().enumerate() {
        for previous in &slots[..index] {
            resources.charge(1)?;
            if previous == slot {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn has_slot(
    atoms: &[PlannedAtom<'_>],
    slot: usize,
    resources: &Resources<'_, '_, '_>,
) -> Result<bool, FormulaFailure> {
    for atom in atoms {
        for &bound in atom.slots.iter() {
            resources.charge(1)?;
            if bound == slot {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn residuals_are_bound(
    atoms: &[PlannedAtom<'_>],
    compares: &[Compare],
    negated: &[Negated<'_>],
    resources: &Resources<'_, '_, '_>,
) -> Result<bool, FormulaFailure> {
    for compare in compares {
        if !has_slot(atoms, compare.left, resources)? || !has_slot(atoms, compare.right, resources)?
        {
            return Ok(false);
        }
    }
    for atom in negated {
        for &slot in atom.slots.iter() {
            if !has_slot(atoms, slot, resources)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn order_connected<'a>(
    mut atoms: Vector<PlannedAtom<'a>>,
    resources: &Resources<'_, '_, '_>,
) -> Result<Option<Vector<PlannedAtom<'a>>>, FormulaFailure> {
    if atoms.is_empty() {
        return Ok(None);
    }
    let mut ordered = Vector::new(resources)?;
    resources.group(atoms.len() as u128)?;
    ordered.push(atoms.values.remove(0), resources)?;
    while !atoms.is_empty() {
        let mut selected = None;
        'candidate: for (index, atom) in atoms.iter().enumerate() {
            for &slot in atom.slots.iter() {
                if has_slot(&ordered, slot, resources)? {
                    selected = Some(index);
                    break 'candidate;
                }
            }
        }
        let Some(index) = selected else {
            return Ok(None);
        };
        // Removal preserves the remaining occurrence order. Admit its shifted
        // cells and removed visit atomically before Vec performs the move.
        resources.group((atoms.len() - index) as u128)?;
        ordered.push(atoms.values.remove(index), resources)?;
    }
    Ok(Some(ordered))
}

type KeyColumns = (Vector<usize>, Vector<usize>);

fn key_columns(
    left_slots: &[usize],
    right_slots: &[usize],
    resources: &Resources<'_, '_, '_>,
) -> Result<Option<KeyColumns>, FormulaFailure> {
    let mut left_keys = Vector::new(resources)?;
    let mut right_keys = Vector::new(resources)?;
    for (right_col, slot) in right_slots.iter().enumerate() {
        for (left_col, left) in left_slots.iter().enumerate() {
            resources.charge(1)?;
            if left == slot {
                left_keys.push(left_col, resources)?;
                right_keys.push(right_col, resources)?;
                break;
            }
        }
    }
    Ok(if left_keys.is_empty() {
        None
    } else {
        Some((left_keys, right_keys))
    })
}

fn term_table<'a>(
    support: &'a Support<'_>,
    predicate: PredicateRef<'_>,
    (from_row, until_row): (usize, Option<usize>),
    arity: usize,
    terms: &mut TermMap<'a>,
    account: &mut impl FnMut(u64) -> Result<(), FormulaFailure>,
    resources: &Resources<'_, '_, '_>,
) -> Result<Option<Atoms>, FormulaFailure> {
    let Some(columns) = load_slice(
        support, predicate, arity, terms, from_row, until_row, resources,
    )?
    else {
        return Ok(None);
    };
    if columns
        .iter()
        .any(|column| column.len() != columns.first().map_or(0, Vec::len))
    {
        return Ok(None);
    }
    // This conversion's comparisons belong to the source account, independently
    // of the join that may consume the resulting atom set.
    Ok(Atoms::from_unsorted(&columns, account)?.ok())
}

fn bindings_to_atoms(
    bindings: &Bindings,
    account: &mut impl FnMut(u64) -> Result<(), FormulaFailure>,
    resources: &Resources<'_, '_, '_>,
) -> Result<Atoms, FormulaFailure> {
    let mut columns = Columns::new(resources)?;
    for index in 0..bindings.width() {
        columns.copy_column(bindings.column(index), resources)?;
    }
    match Atoms::from_unsorted(&columns, account)? {
        Ok(atoms) => Ok(atoms),
        Err(_) => unreachable!("join output columns have equal length"),
    }
}

fn project_slots(
    table: &Atoms,
    slots: &[usize],
    width: usize,
    account: &mut impl FnMut(u64) -> Result<(), FormulaFailure>,
    resources: &Resources<'_, '_, '_>,
) -> Result<Option<OwnedBindings>, FormulaFailure> {
    let mut columns = Columns::new(resources)?;
    for _ in 0..width {
        columns.push_empty(resources)?;
    }
    if width == 0 {
        return columns.bindings(resources);
    }
    let mut map = Vector::new(resources)?;
    map.resize(width, None, resources)?;
    for (column, slot) in slots.iter().copied().enumerate() {
        resources.charge(1)?;
        if slot >= width {
            return Ok(None);
        }
        if map[slot].is_none() {
            map[slot] = Some(column);
        }
    }
    if map.iter().any(Option::is_none) {
        return Ok(None);
    }
    for row in 0..table.len() {
        account(1)?;
        for slot in 0..width {
            columns.push_cell(
                slot,
                table.column(map[slot].expect("checked"))[row],
                resources,
            )?;
        }
    }
    columns.bindings(resources)
}

fn apply_residuals<'a>(
    bindings: &Bindings,
    plan: &Plan<'_>,
    support: &'a Support<'_>,
    terms: &mut TermMap<'a>,
    pending: &[usize],
    account: &mut impl FnMut(u64) -> Result<(), FormulaFailure>,
    resources: &Resources<'_, '_, '_>,
) -> Result<Option<OwnedBindings>, FormulaFailure> {
    // The shared algebra Filter tariff is one candidate visit and one
    // executed residual test. Admit the candidate before copying its row;
    // rejected candidates therefore retain their completed work receipt.
    let mut rows = Columns::new(resources)?;
    let mut comparable = true;
    for index in bindings.row_range() {
        account(1)?;
        let mut row = Vector::new(resources)?;
        row.resize(bindings.width(), 0, resources)?;
        bindings.row_into(index, &mut row);
        let mut keep = true;
        for compare in plan.compares.iter() {
            account(1)?;
            match residual(compare, &row, terms, account, resources)? {
                Some(true) => {}
                Some(false) => {
                    keep = false;
                    break;
                }
                None => {
                    comparable = false;
                    keep = false;
                    break;
                }
            }
        }
        if keep {
            rows.push_vector(row, resources)?;
        }
    }
    if !comparable {
        return Ok(None);
    }
    for negated in plan.negated.iter() {
        if pending.contains(&negated.occurrence) {
            // Settled, not reached: snapshot is incomplete. The hook
            // anti-joins against snapshot ∪ pending after bind.
            continue;
        }
        let Some(table) = term_table(
            support,
            negated.predicate,
            (0, None),
            negated.slots.len(),
            terms,
            account,
            resources,
        )?
        else {
            return Ok(None);
        };
        // Each anti-join visits its remaining candidates in the same order
        // as before. A key comparison uses the join's one-comparison tariff;
        // no table probe or candidate copy occurs after a refused permit.
        retain_rows(&mut rows.values, account, |row, account| {
            account(1)?;
            let mut key = Vector::new(resources)?;
            for &slot in negated.slots.iter() {
                key.push(row[slot], resources)?;
            }
            Ok(!table.contains_with(&key, account)?)
        })?;
        rows.truncate(rows.len(), resources)?;
    }
    let mut columns = Columns::new(resources)?;
    for _ in 0..plan.width {
        columns.push_empty(resources)?;
    }
    for row in rows.iter() {
        account(1)?;
        for (column, &value) in row.iter().enumerate() {
            columns.push_cell(column, value, resources)?;
        }
    }
    columns.bindings(resources)
}

/// Compact retained rows in their original order. Each successful swap
/// advances the retained prefix; refusal discards this private partial result.
fn retain_rows(
    rows: &mut Vec<Vec<i32>>,
    account: &mut impl FnMut(u64) -> Result<(), FormulaFailure>,
    mut keep: impl FnMut(
        &[i32],
        &mut dyn FnMut(u64) -> Result<(), FormulaFailure>,
    ) -> Result<bool, FormulaFailure>,
) -> Result<(), FormulaFailure> {
    let mut retained = 0;
    for index in 0..rows.len() {
        if keep(&rows[index], account)? {
            rows.swap(retained, index);
            retained += 1;
        }
    }
    rows.truncate(retained);
    Ok(())
}

fn residual(
    compare: &Compare,
    row: &[i32],
    terms: &TermMap<'_>,
    account: &mut impl FnMut(u64) -> Result<(), FormulaFailure>,
    resources: &Resources<'_, '_, '_>,
) -> Result<Option<bool>, FormulaFailure> {
    let left = row[compare.left];
    let right = row[compare.right];
    Ok(match compare.relation {
        Relation::Eq => Some(left == right),
        Relation::Neq => Some(left != right),
        Relation::Lt | Relation::Le | Relation::Gt | Relation::Ge => {
            // Catalog identity order is not term order. Forward the existing
            // structural comparison permits, including an unneeded-suffix stop.
            let (Some(left), Some(right)) =
                (terms.get(left, resources)?, terms.get(right, resources)?)
            else {
                return Ok(None);
            };
            let ord = left.compare_ref_with(right, || account(1))?;
            Some(match compare.relation {
                Relation::Lt => ord.is_lt(),
                Relation::Le => ord.is_le(),
                Relation::Gt => ord.is_gt(),
                Relation::Ge => ord.is_ge(),
                Relation::Eq | Relation::Neq => unreachable!("ordered residual"),
            })
        }
    })
}

fn slot(expression: &Expression) -> Option<usize> {
    match expression.nodes.as_slice() {
        [Operation::Variable(slot)] => Some(*slot),
        _ => None,
    }
}

pub(crate) fn charge(
    counters: &mut Counters,
    limits: &FormulaLimits,
    location: ProgramSite,
    amount: u64,
) -> Result<(), FormulaFailure> {
    let mut remaining = amount;
    while remaining > 0 {
        counters.work(limits, location)?;
        remaining -= 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod accounting_tests;

#[cfg(test)]
thread_local! {
    // The hook intentionally executes on the coordinator for every worker count.
    // This private witness distinguishes its family tests from declined routes.
    static TEST_EVALUATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
