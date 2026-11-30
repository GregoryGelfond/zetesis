//! Unit-count bounds across Boolean witnesses.
//!
//! Flat theories use the sparse least-condition anchor join and exact-prefix
//! authentication. Preparation takes O(N + R + U log U + L + (R + C + L)
//! log(A + 1)) work for N nodes, R native rows, U unit rows, C chains, L chain
//! leaves and A distinct row anchors, including the cone summary below.
//! Retained storage is O(U + C); there is no row-by-chain table. With no unit
//! row, preparation allocates nothing and never examines chains.
//!
//! Preparation also records, in one bit per chain, whether the chain's
//! same-kind cone contains a row anchor, the O(N + (C + L) log(A + 1)) part of
//! that total. Every row either discovery below can reach is posted under an
//! anchor of that cone, so a chain whose cone holds none returns at once,
//! without reading its cone or postings.
//!
//! A shared associative DAG can hide an intermediate cut such as `[C,b,d]`
//! inside `((C or b) or d)`. Opaque and fully unfolded minima do not identify
//! every such cut. For a nested Boolean event, walk its same-kind cone and
//! filter its distinct node IDs against the existing row anchors. For a native
//! event, follow the anchor's existing immediate parent edges through same-kind
//! chains. Row discovery uses existing local edge roles: an unrelated shared
//! component does not move a flat anchor off its immutable posting route.
//! Both discoveries are temporary joins, without an ancestor table.
//!
//! Candidates are then authenticated in their actual direction. A Boolean
//! witness implies a row witness when every terminal path meets a row condition;
//! stop at those conditions, including compounds. A row witness implies a
//! OR witness when every row condition occurs in its same-kind cone. A true
//! AND entails all k contained conditions, so a native exclusive upper bound
//! at most k refutes that AND, even when the row has additional terms.
//! For OR the witness is truth; for AND it is falsity. These implications do
//! not require independent conditions. Native rows remain distinct unit terms.
//!
//! One requested cone or ancestor walk visits O(V + E) reachable nodes/edges.
//! Cover authentication adds O(V log(Ur + 1)) comparisons for Ur row terms;
//! containment adds O(Ur) marked-node reads. Discovery adds anchor searches and
//! posting visits. All runtime visits/comparisons are metered and cancellable.
//! Dense buckets may still be expensive. Worker scratch is O(N + E + R + C),
//! reserved lazily with checked allocation and actual-capacity accounting;
//! cloned region knowledge and the flat counter path remain unchanged.
//!
//! Frozen subjects skip this bridge: these are original-subject consequences,
//! never an assumption about arbitrary frozen-reduct interpretations.

#[cfg(test)]
use zetesis_algebra::Failure;
use zetesis_algebra::Quota;

use zetesis_algebra::words::Words;

use std::cmp::Ordering;
use std::num::NonZeroUsize;

use zetesis_algebra::Stop;

use crate::regions::{Chain, Count, Meter, Narrower, NarrowingState, Step, bit, chain_position};

use super::{Adjacency, Row, State, reserve};
#[cfg(test)]
use crate::regions::reason_hooks::NoLog;
use crate::regions::reason_hooks::{Hooks, Visits};

#[cfg(test)]
mod anchors_tests;
#[cfg(test)]
mod cone_skip_tests;
#[cfg(test)]
mod tests;

/// One immutable anchor relation projected to native rows and Boolean chains.
/// Anchor slots cover only distinct first conditions of grouped unit rows;
/// no node-sized offsets or authenticated row/chain pairs are stored.
#[derive(Clone, Debug)]
pub(super) struct Connectives {
    anchors: Vec<usize>,
    rows: Adjacency,
    chains: Adjacency,
    /// Sparse reverse projection, ordered by original chain ID.
    by_chain: Vec<(usize, usize)>,
    /// One bit per chain: set when its same-kind cone, the nodes an expanded
    /// discovery walk collects, contains a row anchor.
    anchored_cones: Words<u64>,
}

impl Connectives {
    /// Retained anchor projections; the enclosing Thresholds owns the header.
    pub(super) fn retained_bytes(&self) -> u128 {
        self.rows.retained_bytes()
            + self.chains.retained_bytes()
            + self.anchors.capacity() as u128 * size_of::<usize>() as u128
            + self.by_chain.capacity() as u128 * size_of::<(usize, usize)>() as u128
            + self.anchored_cones.capacity() as u128 * size_of::<u64>() as u128
    }

    pub(super) fn prepare(
        rows: &[Row],
        chains: &[Chain],
        chain_of: &[Option<NonZeroUsize>],
        extrema: &crate::regions::extrema::Extrema,
        shared_connectives: bool,
    ) -> Result<Option<Self>, Stop> {
        let anchors = anchor_keys(rows)?;
        if anchors.is_empty() {
            // In particular, a Boolean-only theory does not inspect chains.
            return Ok(None);
        }
        let by_chain = chain_anchors(chains, extrema, &anchors)?;
        if by_chain.is_empty() && !shared_connectives {
            return Ok(None);
        }
        let row_postings = Adjacency::build(
            anchors.len(),
            rows.iter().enumerate().filter_map(|(row, data)| {
                data.unit_first().map(|first| {
                    let anchor = anchors.binary_search(&first).expect("prepared row anchor");
                    (anchor, row)
                })
            }),
        )?;
        let chain_postings = Adjacency::build(
            anchors.len(),
            by_chain.iter().map(|&(chain, anchor)| (anchor, chain)),
        )?;
        let anchored_cones = anchored_cones(chains, chain_of, extrema, &anchors)?;
        Ok(Some(Self {
            anchors,
            rows: row_postings,
            chains: chain_postings,
            by_chain,
            anchored_cones,
        }))
    }

    /// Find a processed chain's one anchor, charging each reverse-index probe.
    fn rows_with<Q: Quota + ?Sized, H: Visits>(
        &self,
        chain: usize,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
    ) -> Result<&[usize], H::Error<Q::Error>> {
        let Some(position) = find_with(&self.by_chain, chain, |&(chain, _)| chain, work, hooks)?
        else {
            return Ok(&[]);
        };
        Ok(&self.rows[self.by_chain[position].1])
    }

    /// Whether the chain's same-kind cone contains any row anchor. When it
    /// does not, neither discovery from this chain can reach a row.
    fn anchored_cone(&self, chain: usize) -> bool {
        self.anchored_cones.contains(chain)
    }

    /// A cone node is only a discovery key, not proof of a row relation.
    fn rows_at_with<Q: Quota + ?Sized, H: Visits>(
        &self,
        node: usize,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
    ) -> Result<&[usize], H::Error<Q::Error>> {
        let Some(anchor) = find_with(&self.anchors, node, |&condition| condition, work, hooks)?
        else {
            return Ok(&[]);
        };
        Ok(&self.rows[anchor])
    }

    /// Find a native row's anchor, charging each immutable key probe.
    fn chains_with<Q: Quota + ?Sized, H: Visits>(
        &self,
        first: usize,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
    ) -> Result<&[usize], H::Error<Q::Error>> {
        let Some(anchor) = find_with(&self.anchors, first, |&condition| condition, work, hooks)?
        else {
            return Ok(&[]);
        };
        Ok(&self.chains[anchor])
    }
}

/// Mark each chain whose same-kind cone contains a row anchor. A cone is the
/// chain's root together with, for each leaf, the cone of the same-kind chain
/// that leaf roots, or else the leaf itself: exactly the nodes an expanded
/// discovery walk collects. A flat chain has no same-kind inner chain, so its
/// cone holds its least leaf, the key of its posting. Operands precede their
/// parents, so ascending node order completes every inner chain before an
/// outer one reads it. With N nodes, C chains, L chain leaves and A anchors
/// this takes O(N + (C + L) log(A + 1)) work and retains one bit per chain. A
/// node absent from `chain_of` roots no chain.
fn anchored_cones(
    chains: &[Chain],
    chain_of: &[Option<NonZeroUsize>],
    extrema: &crate::regions::extrema::Extrema,
    anchors: &[usize],
) -> Result<Words<u64>, Stop> {
    let mut marks = Words::<u64>::new(reserve(chains.len().div_ceil(64))?);
    marks.storage_mut().resize(chains.len().div_ceil(64), 0);
    for &link in chain_of.iter().flatten() {
        let chain = chain_position(link);
        let source = &chains[chain];
        let reaches = anchors.binary_search(&source.root).is_ok()
            || source.leaves(extrema).iter().any(|&leaf| {
                match chain_of.get(leaf).copied().flatten().map(chain_position) {
                    Some(inner) if chains[inner].disjunction == source.disjunction => {
                        marks.contains(inner)
                    }
                    _ => anchors.binary_search(&leaf).is_ok(),
                }
            });
        if reaches {
            marks.insert(chain);
        }
    }
    Ok(marks)
}

/// Allocate only after finding a native unit row. Sorting and deduplication
/// retain one key per distinct anchor; the allocation is bounded by unit rows.
fn anchor_keys(rows: &[Row]) -> Result<Vec<usize>, Stop> {
    let count = rows.iter().filter(|row| row.unit_first().is_some()).count();
    let mut anchors = reserve(count)?;
    anchors.extend(rows.iter().filter_map(Row::unit_first));
    anchors.sort_unstable();
    anchors.dedup();
    Ok(anchors)
}

/// Scan each nonempty chain's borrowed leaves once, without reordering them.
/// Only a minimum shared with some native unit row receives a reverse entry.
/// Increasing chain IDs preserve the old parent-posting order at every anchor.
fn chain_anchors(
    chains: &[Chain],
    extrema: &crate::regions::extrema::Extrema,
    anchors: &[usize],
) -> Result<Vec<(usize, usize)>, Stop> {
    let mut reverse = Vec::new();
    for (chain, data) in chains.iter().enumerate() {
        let Some(first) = data.leaves(extrema).iter().min() else {
            continue;
        };
        if let Ok(anchor) = anchors.binary_search(first) {
            reverse.try_reserve(1).map_err(|_| Stop::Allocation)?;
            reverse.push((chain, anchor));
        }
    }
    Ok(reverse)
}

/// A shrinking binary-search interval; charge before reading each candidate.
fn find_with<T, Q: Quota + ?Sized, H: Visits>(
    values: &[T],
    wanted: usize,
    key: impl Fn(&T) -> usize,
    work: &mut Meter<'_, Q>,
    hooks: &mut H,
) -> Result<Option<usize>, H::Error<Q::Error>> {
    let mut start = 0;
    let mut end = values.len();
    while start < end {
        hooks.visit(work)?;
        let middle = start + (end - start) / 2;
        match key(&values[middle]).cmp(&wanted) {
            Ordering::Less => start = middle + 1,
            Ordering::Equal => return Ok(Some(middle)),
            Ordering::Greater => end = middle,
        }
    }
    Ok(None)
}

/// Authenticate the shorter canonical row without reordering borrowed leaves.
/// Distinct leaves at or below the prefix's last condition must all belong to
/// the prefix, and their count must equal its length. Thus no earlier condition
/// is missing or replaced by an unrelated leaf. Larger leaves are extensions.
fn exact_prefix_with<Q: Quota + ?Sized, H: Visits>(
    terms: &[(usize, i128)],
    leaves: &[usize],
    work: &mut Meter<'_, Q>,
    hooks: &mut H,
) -> Result<bool, H::Error<Q::Error>> {
    let prefix = &terms[..terms.len().min(leaves.len())];
    let Some(&(last, _)) = prefix.last() else {
        return Ok(false);
    };
    let mut matched = 0;
    for &leaf in leaves {
        hooks.visit(work)?;
        if leaf <= last {
            if !contains_with(prefix, leaf, work, hooks)? {
                return Ok(false);
            }
            matched += 1;
        }
    }
    Ok(matched == prefix.len())
}

/// The candidate interval shrinks on every comparison. Each actual term read
/// consumes work, including the comparison that finds or rejects membership.
fn contains_with<Q: Quota + ?Sized, H: Visits>(
    terms: &[(usize, i128)],
    leaf: usize,
    work: &mut Meter<'_, Q>,
    hooks: &mut H,
) -> Result<bool, H::Error<Q::Error>> {
    Ok(find_with(terms, leaf, |&(condition, _)| condition, work, hooks)?.is_some())
}

/// A row anchor needs ancestor discovery only if it can enter a shared
/// same-kind path. A connective anchor is kept conservatively because it can
/// itself be a candidate. Otherwise, any longer path begins at an immediate
/// chain parent marked as participating in a same-kind edge. Ordinal parents
/// conservatively keep their existing streamed candidate order. Otherwise,
/// all candidates are immediate flat chains; an authenticated exact prefix must
/// have the same least condition and is already in the immutable postings.
///
/// This is a metered read of existing geometry, not a retained reachability
/// index. It allocates nothing and leaves coverage/containment authentication
/// unchanged. An interrupted applicability query changes no logical state.
fn needs_ancestor_discovery_with<Q: Quota + ?Sized, H: Visits>(
    index: &Narrower,
    anchor: usize,
    work: &mut Meter<'_, Q>,
    hooks: &mut H,
) -> Result<bool, H::Error<Q::Error>> {
    if index.witness_chains.is_empty() {
        return Ok(false);
    }
    hooks.visit(work)?;
    if index.chain_of[anchor].is_some() {
        return Ok(true);
    }
    for parent in index.logical_parents(anchor) {
        hooks.visit(work)?;
        if index.chain_of[parent].is_some_and(|link| {
            let chain = crate::regions::chain_position(link);
            index.chains[chain].ordinal() || crate::regions::witnesses::participates(index, chain)
        }) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn bound(disjunction: bool, leaves: &[usize]) -> i128 {
    if disjunction { 1 } else { leaves.len() as i128 }
}

/// Lower requirements only rise and exclusive upper requirements only fall.
/// A proposal already implied now cannot become useful later in this closure.
/// Keep the same predicate at discovery and before authenticated transport.
fn useful_bound(state: &State, value: bool, bound: i128) -> bool {
    if value {
        state.lower < bound
    } else {
        state.upper.is_none_or(|upper| bound < upper)
    }
}

impl<W: Count, C: crate::regions::ReadingClass, H: Hooks> NarrowingState<'_, W, C, H> {
    /// A processed true Boolean prefix supplies a lower bound to its native
    /// extension; a false Boolean extension supplies an exclusive upper bound
    /// to its native prefix. Each candidate is authenticated before transport.
    pub(in crate::regions) fn threshold_connective<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        chain: usize,
        value: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let source = &index.chains[chain];
        if value != source.disjunction {
            // teach_chain already forced every leaf of a true And or false Or.
            // Processed condition events establish the same lower bound (all
            // prefix leaves true) or a stronger upper bound (all terms false)
            // wherever that Boolean requirement could be transported.
            return Ok(Step::Unchanged);
        }
        let Some(anchors) = &index.thresholds.connectives else {
            return Ok(Step::Unchanged);
        };
        if !anchors.anchored_cone(chain) {
            // Both discoveries below reach rows only through an anchor in this
            // chain's same-kind cone: an expanded walk reads the anchors of the
            // cone's nodes, and a flat chain's posting is keyed by its least
            // leaf. With no anchor there is no candidate row to transport.
            return Ok(Step::Unchanged);
        }
        let expanded = crate::regions::witnesses::expands(index, chain);
        let rows = if expanded {
            // Each distinct cone node has at most one anchor slot, and each
            // row has one anchor. Thus this temporary join emits no row twice.
            self.lists
                .witnesses
                .cone_with(index, chain, work, &mut self.hooks)?;
            self.lists.witnesses.clear_candidates();
            for position in 0..self.lists.witnesses.prepared().len() {
                let node = self.lists.witnesses.prepared()[position];
                for &row in anchors.rows_at_with(node, work, &mut self.hooks)? {
                    self.hooks.visit(work)?;
                    let proposed = if value {
                        1
                    } else {
                        index.thresholds.rows[row].terms.len() as i128
                    };
                    // Discovery still visits every posting. Charge this extra
                    // state read before retaining only potentially useful IDs;
                    // authentication and its later recheck keep survivor order.
                    self.hooks.visit(work)?;
                    if useful_bound(&self.known.thresholds[row], value, proposed) {
                        self.lists
                            .witnesses
                            .push_candidate_with(row, work, &mut self.hooks)?;
                    }
                }
            }
            &[][..]
        } else {
            anchors.rows_with(chain, work, &mut self.hooks)?
        };
        let count = if expanded {
            self.lists.witnesses.candidates().len()
        } else {
            rows.len()
        };
        let mut step = Step::Unchanged;
        // Authentication reuses witness scratch, so release each candidate
        // borrow before walking its cone. Candidate IDs remain unchanged.
        let mut position = 0;
        while position < count {
            let row = if expanded {
                self.lists.witnesses.candidates()[position]
            } else {
                rows[position]
            };
            position += 1;
            self.hooks.visit(work)?;
            let data = &index.thresholds.rows[row];
            let length = data.terms.len();
            let bound = if expanded && !source.disjunction {
                length as i128
            } else {
                bound(source.disjunction, source.leaves(&index.extrema))
            };
            if !useful_bound(&self.known.thresholds[row], value, bound) {
                continue;
            }
            let authenticated =
                self.connective_matches_row(index, chain, row, expanded, value, work)?;
            if !authenticated {
                continue;
            }
            self.row_requirement_from_node(row, !value, source.root, value, work)?;
            if value {
                self.known.thresholds[row].lower = bound;
            } else {
                self.known.thresholds[row].upper = Some(bound);
            }
            self.lists.queue_threshold(row);
            step = step.join(self.threshold_row(index, row, None, work)?);
            if step == Step::Contradiction {
                return Ok(step);
            }
            step = Step::Changed;
        }
        Ok(step)
    }

    /// Authenticate a discovered Boolean witness against the row before its
    /// requirement is transported. Discovery alone supplies no entailment.
    fn connective_matches_row<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        chain: usize,
        row: usize,
        expanded: bool,
        value: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<bool, H::Error<Q::Error>> {
        let source = &index.chains[chain];
        let data = &index.thresholds.rows[row];
        let length = data.terms.len();
        Ok(if expanded {
            self.lists.witnesses.covered_by_with(
                index,
                chain,
                work,
                &mut self.hooks,
                |node, work, hooks| contains_with(&data.terms, node, work, hooks),
            )?
        } else {
            let compatible = if value {
                source.leaves(&index.extrema).len() <= length
            } else {
                source.leaves(&index.extrema).len() >= length
            };
            compatible
                && exact_prefix_with(
                    &data.terms,
                    source.leaves(&index.extrema),
                    work,
                    &mut self.hooks,
                )?
        })
    }

    /// Compose native-prefix transport with Boolean endpoints discovered for
    /// the same dirty requirement. Both consume original row state and stop at
    /// the first contradiction, without charging the remaining neighbours.
    pub(in crate::regions) fn threshold_requirements<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        row: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let mut step = self.threshold_prefixes(index, row, work)?;
        if step == Step::Contradiction {
            return Ok(step);
        }
        step = step.join(self.threshold_capacity(index, row, work)?);
        if step == Step::Contradiction {
            return Ok(step);
        }
        let Some(anchors) = &index.thresholds.connectives else {
            return Ok(step);
        };
        let data = &index.thresholds.rows[row];
        let Some(first) = data.unit_first() else {
            return Ok(step);
        };
        let source = self.known.thresholds[row];
        let length = data.terms.len();
        if source.lower < 1 && source.upper.is_none_or(|upper| upper > length as i128) {
            return Ok(step);
        }
        let shared = needs_ancestor_discovery_with(index, first, work, &mut self.hooks)?;
        let chains = if shared {
            // Discovery follows one connective per branch. An irrelevant
            // polarity stays irrelevant along that branch. A known absorbing
            // truth (OR sure / AND never) already entails that same truth at
            // every ancestor; ordinary node events complete it if still pending.
            // Keep the opposite-known polarity: authentication may refute it.
            let sure = &*self.known.sure;
            let never = &*self.known.never;
            self.lists.witnesses.parent_chains_with(
                index,
                first,
                work,
                &mut self.hooks,
                |chain| {
                    if chain.disjunction {
                        source.lower >= 1 && !bit(sure, chain.root)
                    } else {
                        source.upper.is_some_and(|upper| upper <= length as i128)
                            && !bit(never, chain.root)
                    }
                },
            )?;
            &[][..]
        } else {
            anchors.chains_with(first, work, &mut self.hooks)?
        };
        let count = if shared {
            self.lists.witnesses.candidates().len()
        } else {
            chains.len()
        };
        // Cone walks mutate scratch without changing this candidate sequence.
        let mut position = 0;
        while position < count {
            let chain_index = if shared {
                self.lists.witnesses.candidates()[position]
            } else {
                chains[position]
            };
            position += 1;
            self.hooks.visit(work)?;
            let chain = &index.chains[chain_index];
            // Keep the cheap truth and bound filters before any cone walk.
            let sure =
                chain.disjunction && source.lower >= 1 && !self.known.sure.contains(chain.root);
            let never = !chain.disjunction
                && source.upper.is_some_and(|upper| upper <= length as i128)
                && !self.known.never.contains(chain.root);
            if !(sure || never) {
                continue;
            }
            let expanded = crate::regions::witnesses::expands(index, chain_index);
            let authenticated = if expanded {
                self.row_cone_matches(index, row, chain_index, source, sure, work)?
            } else {
                let bound = bound(chain.disjunction, chain.leaves(&index.extrema));
                let compatible =
                    (sure && length <= chain.leaves(&index.extrema).len() && source.lower >= bound)
                        || (never
                            && length >= chain.leaves(&index.extrema).len()
                            && source.upper.is_some_and(|upper| upper <= bound));
                compatible
                    && exact_prefix_with(
                        &data.terms,
                        chain.leaves(&index.extrema),
                        work,
                        &mut self.hooks,
                    )?
            };
            if !authenticated {
                continue;
            }
            step = step.join(if sure {
                self.row_node(index, row, chain.root, true, work)?
            } else {
                self.row_node(index, row, chain.root, false, work)?
            });
            if step == Step::Contradiction {
                return Ok(step);
            }
        }
        Ok(step)
    }

    /// Authenticate a captured row requirement against an expanded witness
    /// cone. Every condition read retains its original charge and order.
    fn row_cone_matches<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        row: usize,
        chain_index: usize,
        source: State,
        sure: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<bool, H::Error<Q::Error>> {
        let data = &index.thresholds.rows[row];
        let length = data.terms.len();
        self.lists
            .witnesses
            .mark_cone_with(index, chain_index, work, &mut self.hooks)?;
        let mut contained = 0;
        for &(condition, _) in &data.terms {
            self.hooks.visit(work)?;
            contained += usize::from(self.lists.witnesses.visited(condition));
        }
        Ok(if sure {
            contained == length
        } else {
            // A true AND makes every contained row condition true.
            // Retain the exact-prefix inference when this native row
            // has extra terms but its exclusive upper bound is tight.
            source.upper.is_some_and(|upper| upper <= contained as i128)
        })
    }
}

#[cfg(test)]
fn exact_prefix<Q: Quota + ?Sized>(
    terms: &[(usize, i128)],
    leaves: &[usize],
    work: &mut Meter<'_, Q>,
) -> Result<bool, Failure<Q::Error>> {
    exact_prefix_with(terms, leaves, work, &mut NoLog)
}

#[cfg(test)]
fn needs_ancestor_discovery<Q: Quota + ?Sized>(
    index: &Narrower,
    anchor: usize,
    work: &mut Meter<'_, Q>,
) -> Result<bool, Failure<Q::Error>> {
    needs_ancestor_discovery_with(index, anchor, work, &mut NoLog)
}
#[cfg(test)]
impl Connectives {
    fn rows<Q: Quota + ?Sized>(
        &self,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<&[usize], Failure<Q::Error>> {
        self.rows_with(chain, work, &mut NoLog)
    }
    fn rows_at<Q: Quota + ?Sized>(
        &self,
        node: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<&[usize], Failure<Q::Error>> {
        self.rows_at_with(node, work, &mut NoLog)
    }
    fn chains<Q: Quota + ?Sized>(
        &self,
        first: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<&[usize], Failure<Q::Error>> {
        self.chains_with(first, work, &mut NoLog)
    }
}
