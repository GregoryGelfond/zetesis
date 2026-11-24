//! Lazy distinct-leaf views of shared associative connectives.
//!
//! Single-parent chain counters remain the ordinary path. A shared same-kind
//! child is a compact DAG boundary, not a logical boundary for associativity or
//! idempotence. The optional view unfolds only those same-kind links. It keeps
//! no leaf-to-ancestor transpose and no flattened prefix table.
//!
//! Preparation marks affected chains in O(C + L), with C chain roots and L
//! existing chain leaves. A requested view costs O(V + E) for its reachable
//! same-kind cone, using generation marks, continuation frames and an optional
//! collected node/leaf vector. Cover authentication stops at its first failure;
//! neither it nor a witness fold schedules unread sibling edges.
//! Retained walker scratch is O(N + E + C), with N theory nodes. Reservations are
//! fallible, each initialized mark and visited node/edge is charged, and the
//! caller's normal work quota/cancellation contract applies. The scratch never
//! enters cloned region knowledge; every narrowing clears abandoned dirty work.
//!
//! When an inner leaf changes without deciding its shared parent, dirty notices
//! follow only existing immediate same-kind parent edges. Coalescing bounds the
//! pending queue by C. Only a required nested witness scans its distinct leaves;
//! no unrelated flat chain changes its counter algorithm. Repeated notices can
//! revisit cones, so this trades runtime work for compact retained storage.
//! Settled roots do not relay possibility notices: ordinary truth events have
//! already informed their parents and forced any required descendants. Their own
//! required witness check remains independent of that notification rule.
//! Enqueue sites apply the same relevance rule after updating operand counters.
//! A settled root enters the queue only for a remaining expanded unit obligation;
//! a later root truth event seeds that obligation if it becomes required later.
//! Frozen closure enables associative witness views for native extrema too;
//! a masked same-kind child is an opaque falsum. Numeric bound bridges remain
//! original-only and are never transplanted into a frozen reduct.

use zetesis_algebra::{Failure, Quota};

use std::num::NonZeroUsize;
use std::ops::ControlFlow;

use zetesis_algebra::{Stop, words::Words};

use super::reason_hooks::{Facts, Hooks, NoLog, Scope, Visits};
use super::reasons::{Decline, Event, Refusal, Unexplained};
use super::{Chain, Count, Meter, Narrower, NarrowingState, Step, bit, chain_position, flag_words};
mod used;

const EXPAND: u8 = 1;
const DIRTY: u8 = 2;

pub(super) fn nested(
    chains: &[Chain],
    chain_of: &[Option<NonZeroUsize>],
    extrema: &super::extrema::Extrema,
) -> Result<Vec<u8>, Stop> {
    let has_child = |chain: &Chain| {
        chain.leaves(extrema).iter().any(|&operand| {
            chain_of[operand]
                .is_some_and(|link| chains[chain_position(link)].disjunction == chain.disjunction)
        })
    };
    if !chains.iter().any(has_child) {
        return Ok(Vec::new());
    }
    let mut roles = Vec::new();
    roles
        .try_reserve_exact(chains.len())
        .map_err(|_| Stop::Allocation)?;
    roles.resize(chains.len(), 0);
    for (parent, chain) in chains.iter().enumerate() {
        for &operand in chain.leaves(extrema) {
            if let Some(link) = chain_of[operand] {
                let child = chain_position(link);
                if chains[child].disjunction == chain.disjunction {
                    roles[parent] |= EXPAND | DIRTY;
                    roles[child] |= DIRTY;
                }
            }
        }
    }
    Ok(roles)
}

pub(super) fn expands(index: &Narrower, chain: usize) -> bool {
    index
        .witness_chains
        .get(chain)
        .is_some_and(|role| role & EXPAND != 0)
}

pub(super) fn participates(index: &Narrower, chain: usize) -> bool {
    index
        .witness_chains
        .get(chain)
        .is_some_and(|role| role & DIRTY != 0)
}

/// A suspended same-kind chain: children before `next_child` were scheduled in
/// order; the remaining borrowed operands have not been read. Only IDs and an
/// offset persist, so no borrow or formula authority enters worker scratch.
#[derive(Clone, Copy, Debug)]
struct Frame {
    chain: usize,
    next_child: usize,
}

/// A visitor either descends, prunes this node's children, or stops the walk.
/// Pruning a covered compound is different from stopping at an uncovered leaf.
enum Visit {
    Descend,
    Prune,
    Stop,
}

#[derive(Debug, Default)]
pub(super) struct Scratch {
    seen: Vec<u32>,
    generation: u32,
    stack: Vec<usize>,
    frames: Vec<Frame>,
    leaves: Vec<usize>,
    candidates: Vec<usize>,
    dirty: Vec<usize>,
    pending: Words<u64>,
}

impl Scratch {
    pub(super) fn retained_bytes(&self) -> u128 {
        (self.stack.capacity()
            + self.leaves.capacity()
            + self.candidates.capacity()
            + self.dirty.capacity()) as u128
            * size_of::<usize>() as u128
            + self.frames.capacity() as u128 * size_of::<Frame>() as u128
            + self.seen.capacity() as u128 * size_of::<u32>() as u128
            + self.pending.capacity() as u128 * size_of::<u64>() as u128
    }

    pub(super) fn clear(&mut self) {
        for &chain in &self.dirty {
            self.pending.remove(chain);
        }
        self.dirty.clear();
        self.candidates.clear();
        self.stack.clear();
        self.frames.clear();
        self.leaves.clear();
    }

    pub(super) fn prepare_dirty(&mut self, chains: usize) -> Result<(), Stop> {
        self.dirty
            .try_reserve_exact(chains.saturating_sub(self.dirty.len()))
            .map_err(|_| Stop::Allocation)?;
        let words = flag_words(chains);
        let pending = self.pending.storage_mut();
        if pending.len() < words {
            pending
                .try_reserve_exact(words - pending.len())
                .map_err(|_| Stop::Allocation)?;
            pending.resize(words, 0);
        }
        Ok(())
    }

    pub(super) fn queue_dirty(&mut self, chain: usize) {
        if !self.pending.contains(chain) {
            self.pending.insert(chain);
            self.dirty.push(chain);
        }
    }

    pub(super) fn next_dirty(&mut self) -> Option<usize> {
        let chain = self.dirty.pop()?;
        self.pending.remove(chain);
        Some(chain)
    }

    pub(super) fn prepare_dirty_with<Q: Quota + ?Sized, H: Visits>(
        &mut self,
        chains: usize,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
    ) -> Result<(), H::Error<Q::Error>> {
        if H::BOUNDED {
            hooks.visit(work)?;
            if self.dirty.capacity() < chains || self.pending.len() < flag_words(chains) {
                return Err(H::declined(Decline::Capacity));
            }
            Ok(())
        } else {
            self.prepare_dirty(chains).map_err(Into::into)
        }
    }

    pub(super) fn queue_dirty_with<Q: Quota + ?Sized, H: Visits>(
        &mut self,
        chain: usize,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
    ) -> Result<(), H::Error<Q::Error>> {
        if !self.pending.contains(chain) {
            hooks.queue(self.dirty.len(), self.dirty.capacity(), work)?;
        }
        self.queue_dirty(chain);
        Ok(())
    }

    pub(super) fn push_candidate_with<Q: Quota + ?Sized, H: Visits>(
        &mut self,
        candidate: usize,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
    ) -> Result<(), H::Error<Q::Error>> {
        push_with(&mut self.candidates, candidate, work, hooks)
    }

    /// Borrow the ordinary leaves or prepare one expanded view. Every view has
    /// distinct node IDs in first left-to-right occurrence order. A shared child
    /// may occur on several paths, but its descendants are expanded only once.
    pub(super) fn read_with<'a, Q: Quota + ?Sized, H: Visits>(
        &'a mut self,
        index: &'a Narrower,
        chain: usize,
        frozen: Option<&[bool]>,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
    ) -> Result<&'a [usize], H::Error<Q::Error>> {
        if !expands(index, chain) {
            return Ok(index.chains[chain].leaves(&index.extrema));
        }
        // The visitor's begin clears the scratch's leaf vector. Lend its
        // reusable allocation to the collecting adapter, then restore it on
        // every outcome, including a refused walk or fallible leaf push.
        let mut leaves = std::mem::take(&mut self.leaves);
        leaves.clear();
        let result =
            self.visit_expanded_with(index, chain, frozen, work, hooks, |leaf, work, hooks| {
                push_with(&mut leaves, leaf, work, hooks)?;
                Ok(ControlFlow::Continue(()))
            });
        self.leaves = leaves;
        result.map(|_| ())?;
        Ok(&self.leaves)
    }

    /// Fold distinct witnesses in the collecting view's traversal order.
    /// The caller has selected an expanding chain. One continuation frame per
    /// active same-kind ancestor reads child edges only as they are reached;
    /// stopping after a witness or two open leaves does not prepare later siblings.
    /// Node and edge visits are charged here, while the visitor charges its own
    /// leaf reads. A complete walk retains its node/edge receipt; an early stop
    /// omits unread edges as well as nodes. First-use marks still cost O(N).
    /// Frames use O(D) scratch for active depth D, counted at actual capacity.
    /// Breaks and errors may leave frames; the next walk clears them and advances
    /// the same generation marks. A fold never allocates a leaf-result vector.
    fn visit_expanded_with<Q: Quota + ?Sized, H: Visits>(
        &mut self,
        index: &Narrower,
        chain: usize,
        frozen: Option<&[bool]>,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
        mut leaf: impl FnMut(
            usize,
            &mut Meter<'_, Q>,
            &mut H,
        ) -> Result<ControlFlow<()>, H::Error<Q::Error>>,
    ) -> Result<ControlFlow<()>, H::Error<Q::Error>> {
        self.visit_nodes_with(
            index,
            chain,
            frozen,
            work,
            hooks,
            |node, branch, work, hooks| {
                if branch {
                    Ok(Visit::Descend)
                } else {
                    leaf(node, work, hooks).map(|flow| match flow {
                        ControlFlow::Continue(()) => Visit::Prune,
                        ControlFlow::Break(()) => Visit::Stop,
                    })
                }
            },
        )
    }

    /// Visit distinct nodes in first-occurrence depth-first order. A branch is
    /// an active same-kind chain; the visitor may prune it before any child edge
    /// is read. Generation marks coalesce repeated paths. The one frame stack
    /// serves witness folds, cover authentication and complete cone collection.
    /// Every encountered node and consumed edge is charged, including duplicate
    /// node encounters. Failure leaves only scratch; the next begin discards it.
    fn visit_nodes_with<Q: Quota + ?Sized, H: Visits>(
        &mut self,
        index: &Narrower,
        chain: usize,
        frozen: Option<&[bool]>,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
        mut visit: impl FnMut(
            usize,
            bool,
            &mut Meter<'_, Q>,
            &mut H,
        ) -> Result<Visit, H::Error<Q::Error>>,
    ) -> Result<ControlFlow<()>, H::Error<Q::Error>> {
        self.begin_with(index.parents.len(), work, hooks)?;
        let mut node = index.chains[chain].root;
        let disjunction = index.chains[chain].disjunction;
        loop {
            hooks.visit(work)?;
            if !self.visited(node) {
                self.seen[node] = self.generation;
                let inner = index.chain_of[node].map(chain_position).filter(|&inner| {
                    index.chains[inner].disjunction == disjunction
                        && frozen.is_none_or(|truth| truth[node])
                });
                match visit(node, inner.is_some(), work, hooks)? {
                    Visit::Descend => {
                        if let Some(inner) = inner {
                            push_with(
                                &mut self.frames,
                                Frame {
                                    chain: inner,
                                    next_child: 0,
                                },
                                work,
                                hooks,
                            )?;
                        }
                    }
                    Visit::Prune => {}
                    Visit::Stop => return Ok(ControlFlow::Break(())),
                }
            }
            let Some(next) = self.next_child_with(index, work, hooks)? else {
                return Ok(ControlFlow::Continue(()));
            };
            node = next;
        }
    }

    /// Resume the deepest unfinished chain, discarding completed frames.
    /// Each advance consumes one previously unread edge; a completed frame is
    /// popped once. A refusal precedes the edge read and leaves its cursor intact.
    fn next_child_with<Q: Quota + ?Sized, H: Visits>(
        &mut self,
        index: &Narrower,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
    ) -> Result<Option<usize>, H::Error<Q::Error>> {
        while let Some(frame) = self.frames.last_mut() {
            let children = index.chains[frame.chain].leaves(&index.extrema);
            if frame.next_child == children.len() {
                if H::BOUNDED {
                    hooks.visit(work)?;
                }
                self.frames.pop();
                continue;
            }
            hooks.visit(work)?;
            let child = children[frame.next_child];
            frame.next_child += 1;
            return Ok(Some(child));
        }
        Ok(None)
    }

    pub(super) fn prepared(&self) -> &[usize] {
        &self.leaves
    }

    pub(super) fn clear_candidates(&mut self) {
        self.candidates.clear();
    }

    pub(super) fn candidates(&self) -> &[usize] {
        &self.candidates
    }

    /// Collect the same-kind cone, including compound conditions and its root.
    /// A native row can name a cut through this cone, rather than just its
    /// opaque or fully unfolded boundary. Distinct nodes occur once.
    pub(super) fn cone_with<Q: Quota + ?Sized, H: Visits>(
        &mut self,
        index: &Narrower,
        chain: usize,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
    ) -> Result<(), H::Error<Q::Error>> {
        // Keep the collecting allocation observable even after a refused walk.
        let mut nodes = std::mem::take(&mut self.leaves);
        nodes.clear();
        let result =
            self.visit_nodes_with(index, chain, None, work, hooks, |node, _, work, hooks| {
                push_with(&mut nodes, node, work, hooks)?;
                Ok(Visit::Descend)
            });
        self.leaves = nodes;
        result.map(|_| ())
    }

    /// Mark the complete same-kind cone without collecting a node sequence.
    /// Membership-only consumers use the same traversal, generation marks and
    /// node/edge receipt as `cone`; no result-vector capacity is requested.
    /// The next walk invalidates these marks, including after a refused prefix.
    pub(super) fn mark_cone_with<Q: Quota + ?Sized, H: Visits>(
        &mut self,
        index: &Narrower,
        chain: usize,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
    ) -> Result<(), H::Error<Q::Error>> {
        self.visit_nodes_with(index, chain, None, work, hooks, |_, _, _, _| {
            Ok(Visit::Descend)
        })
        .map(|_| ())
    }

    pub(super) fn visited(&self, node: usize) -> bool {
        self.seen[node] == self.generation
    }

    /// Every terminal path must meet a caller-approved condition. Stop at such
    /// a condition before unfolding it: a row may name a compound condition.
    /// An uncovered opaque endpoint refutes this structural implication only.
    /// Its unread siblings are neither scheduled nor charged. Complete coverage
    /// retains the previous node/edge receipt and first-occurrence callback order.
    pub(super) fn covered_by_with<Q: Quota + ?Sized, H: Visits>(
        &mut self,
        index: &Narrower,
        chain: usize,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
        mut covers: impl FnMut(usize, &mut Meter<'_, Q>, &mut H) -> Result<bool, H::Error<Q::Error>>,
    ) -> Result<bool, H::Error<Q::Error>> {
        self.visit_nodes_with(
            index,
            chain,
            None,
            work,
            hooks,
            |node, branch, work, hooks| {
                Ok(if covers(node, work, hooks)? {
                    Visit::Prune
                } else if branch {
                    Visit::Descend
                } else {
                    Visit::Stop
                })
            },
        )
        .map(|flow| flow.is_continue())
    }

    /// Discover candidate chain roots from one row anchor using the existing
    /// immediate-parent transpose. Initial parents may use either connective;
    /// each subsequent path retains that connective. The anchor itself is also
    /// a candidate when it names a live chain. Results are distinct, with no
    /// retained row-by-chain or leaf-by-ancestor relation. The caller may prune
    /// a branch only when no same-kind ancestor needs this requirement: either
    /// its polarity is irrelevant, or this root already has the absorbing truth
    /// that ordinary node events propagate to every same-kind ancestor.
    pub(super) fn parent_chains_with<Q: Quota + ?Sized, H: Visits>(
        &mut self,
        index: &Narrower,
        condition: usize,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
        mut relevant: impl FnMut(&Chain) -> bool,
    ) -> Result<(), H::Error<Q::Error>> {
        self.begin_with(index.parents.len(), work, hooks)?;
        self.candidates.clear();
        if index.chain_of[condition].is_some() {
            push_with(&mut self.stack, condition, work, hooks)?;
        }
        for parent in index.logical_parents(condition).rev() {
            hooks.visit(work)?;
            if index.chain_of[parent].is_some() {
                push_with(&mut self.stack, parent, work, hooks)?;
            }
        }
        while let Some(node) = self.stack.pop() {
            hooks.visit(work)?;
            if self.visited(node) {
                continue;
            }
            self.seen[node] = self.generation;
            let chain = chain_position(index.chain_of[node].expect("queued live chain"));
            if !relevant(&index.chains[chain]) {
                continue;
            }
            self.push_candidate_with(chain, work, hooks)?;
            for parent in index.logical_parents(node).rev() {
                hooks.visit(work)?;
                if let Some(link) = index.chain_of[parent]
                    && index.chains[chain_position(link)].disjunction
                        == index.chains[chain].disjunction
                {
                    push_with(&mut self.stack, parent, work, hooks)?;
                }
            }
        }
        Ok(())
    }

    fn begin_with<Q: Quota + ?Sized, H: Visits>(
        &mut self,
        nodes: usize,
        work: &mut Meter<'_, Q>,
        hooks: &mut H,
    ) -> Result<(), H::Error<Q::Error>> {
        self.stack.clear();
        self.frames.clear();
        self.leaves.clear();
        if H::BOUNDED {
            hooks.visit(work)?;
            if self.seen.capacity() < nodes {
                return Err(H::declined(Decline::Capacity));
            }
        } else {
            self.seen
                .try_reserve_exact(nodes.saturating_sub(self.seen.len()))
                .map_err(|_| Stop::Allocation)?;
        }
        while self.seen.len() < nodes {
            hooks.visit(work)?;
            self.seen.push(0);
        }
        if self.generation == u32::MAX {
            for seen in &mut self.seen {
                hooks.visit(work)?;
                *seen = 0;
            }
            self.generation = 0;
        }
        self.generation += 1;
        Ok(())
    }
}

fn push_with<T, Q: Quota + ?Sized, H: Visits>(
    values: &mut Vec<T>,
    value: T,
    work: &mut Meter<'_, Q>,
    hooks: &mut H,
) -> Result<(), H::Error<Q::Error>> {
    if H::BOUNDED {
        hooks.queue(values.len(), values.capacity(), work)?;
    } else {
        values.try_reserve(1).map_err(|_| Stop::Allocation)?;
    }
    values.push(value);
    Ok(())
}

impl<W: Count, C: crate::regions::ReadingClass, H: Hooks> NarrowingState<'_, W, C, H> {
    /// Select a change that can still inform a shared ancestor or establish
    /// an expanded unit consequence. Counts describe processed events, so callers
    /// first account for a changed operand. Truth bits may precede their events:
    /// a newly required root also reaches this operation from `teach_operands`.
    /// The caller has selected a participating shared chain before consulting
    /// dynamic truth: `participates`, `expands` or a shared same-kind edge
    /// establishes that immutable role. Unrelated chains never need this test.
    /// Frozen falsum roots and unrelated chains have no associative obligation.
    #[inline]
    pub(super) fn needs_witness_notification(
        &self,
        index: &Narrower,
        chain: usize,
        frozen: Option<&[bool]>,
    ) -> bool {
        if frozen.is_some() && index.extrema.is_empty() {
            return false;
        }
        debug_assert!(participates(index, chain));
        let role = index.witness_chains[chain];
        // A processed witness establishes the required root truth in the same
        // operand event. Contradictory events stop before reaching this helper;
        // otherwise that truth persists, so neither relay nor unit work remains.
        if self.known.witnessed.contains(chain) {
            return false;
        }
        let source = &index.chains[chain];
        if frozen.is_some_and(|truth| !truth[source.root]) {
            return false;
        }
        let (required, neutral) = if source.disjunction {
            (&self.known.sure, &self.known.never)
        } else {
            (&self.known.never, &self.known.sure)
        };
        !neutral.contains(source.root) && (role & EXPAND != 0 || !required.contains(source.root))
    }

    pub(super) fn witness_changed<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        chain: usize,
        frozen: Option<&[bool]>,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        self.hooks.visit(work)?;
        let source = &index.chains[chain];
        if frozen.is_some_and(|truth| !truth[source.root]) {
            return Ok(Step::Unchanged);
        }
        // Ordinary node events drain first. A settled source has therefore
        // already informed its parents: an absorbing value settles them, and a
        // neutral value forces this source's operands. Only an unknown source
        // must relay a change in its possible witnesses through the shared DAG.
        if !self.known.sure.contains(source.root) && !self.known.never.contains(source.root) {
            for parent in index.logical_parents(source.root) {
                self.hooks.visit(work)?;
                if let Some(link) = index.chain_of[parent] {
                    let parent = chain_position(link);
                    if index.chains[parent].disjunction == source.disjunction
                        && self.needs_witness_notification(index, parent, frozen)
                    {
                        self.lists
                            .witnesses
                            .queue_dirty_with(parent, work, &mut self.hooks)?;
                    }
                }
            }
        }
        if !expands(index, chain)
            || !if source.disjunction {
                self.known.sure.contains(source.root)
            } else {
                self.known.never.contains(source.root)
            }
            || self.known.witnessed.contains(chain)
        {
            return Ok(Step::Unchanged);
        }
        let mut candidate = None;
        let known = &self.known;
        let outcome = self.lists.witnesses.visit_expanded_with(
            index,
            chain,
            frozen,
            work,
            &mut self.hooks,
            |leaf, work, hooks| {
                hooks.visit(work)?;
                let (witness, neutral) = if source.disjunction {
                    (known.sure.contains(leaf), known.never.contains(leaf))
                } else {
                    (known.never.contains(leaf), known.sure.contains(leaf))
                };
                if witness {
                    return Ok(ControlFlow::Break(()));
                }
                if !neutral {
                    if candidate.is_some() {
                        return Ok(ControlFlow::Break(()));
                    }
                    candidate = Some(leaf);
                }
                Ok(ControlFlow::Continue(()))
            },
        )?;
        if outcome.is_break() {
            return Ok(Step::Unchanged);
        }
        self.finish_witness_change(index, chain, frozen, candidate, work)
    }

    /// Publish the complete witness antecedents only after the first traversal
    /// established zero or one candidate on these unchanged masks.
    fn finish_witness_change<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        chain: usize,
        frozen: Option<&[bool]>,
        candidate: Option<usize>,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let source = &index.chains[chain];
        // The first complete traversal established zero or one candidate.
        // Only Logged repeats that same traversal to copy actual antecedent
        // cones. NoLog and Probe do not construct this explanation.
        let witnesses = &mut self.lists.witnesses;
        let sure = &*self.known.sure;
        let never = &*self.known.never;
        self.hooks.reason(work, |log, event, facts| {
            let target = candidate.map_or(facts.contradiction(), |leaf| {
                Facts::node(leaf, source.disjunction)
            });
            log.rule_with(target, event, |rule, event| {
                rule.include(Facts::node(source.root, source.disjunction), event)?;
                let (work, remaining, byte_limit, peak) = event.parts();
                let mut scope = Scope {
                    remaining,
                    byte_limit,
                    peak,
                };
                let completed = witnesses.visit_expanded_with(
                    index,
                    chain,
                    frozen,
                    work,
                    &mut scope,
                    |leaf, work, scope| {
                        scope.visit(work)?;
                        if Some(leaf) != candidate {
                            let neutral = if source.disjunction {
                                bit(never, leaf)
                            } else {
                                bit(sure, leaf)
                            };
                            if !neutral {
                                return Err(Refusal::Unexplained(Unexplained::MissingReason));
                            }
                            let mut event =
                                Event::new(work, scope.remaining, scope.byte_limit, scope.peak);
                            rule.include(Facts::node(leaf, !source.disjunction), &mut event)?;
                        }
                        Ok(ControlFlow::Continue(()))
                    },
                )?;
                if completed.is_break() {
                    return Err(Refusal::Unexplained(Unexplained::MissingReason));
                }
                Ok(())
            })
        })?;
        match candidate {
            None => Ok(Step::Contradiction),
            Some(leaf) => self.finish_reasoned_node(leaf, source.disjunction, work),
        }
    }
}

#[cfg(test)]
mod tests;

impl Scratch {
    pub(super) fn read<'a, Q: Quota + ?Sized>(
        &'a mut self,
        index: &'a Narrower,
        chain: usize,
        frozen: Option<&[bool]>,
        work: &mut Meter<'_, Q>,
    ) -> Result<&'a [usize], Failure<Q::Error>> {
        self.read_with(index, chain, frozen, work, &mut NoLog)
    }
    #[cfg(test)]
    fn visit_expanded<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        chain: usize,
        frozen: Option<&[bool]>,
        work: &mut Meter<'_, Q>,
        mut leaf: impl FnMut(usize, &mut Meter<'_, Q>) -> Result<ControlFlow<()>, Failure<Q::Error>>,
    ) -> Result<ControlFlow<()>, Failure<Q::Error>> {
        self.visit_expanded_with(index, chain, frozen, work, &mut NoLog, |node, work, _| {
            leaf(node, work)
        })
    }
    #[cfg(test)]
    pub(super) fn cone<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), Failure<Q::Error>> {
        self.cone_with(index, chain, work, &mut NoLog)
    }
    #[cfg(test)]
    fn mark_cone<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), Failure<Q::Error>> {
        self.mark_cone_with(index, chain, work, &mut NoLog)
    }
    #[cfg(test)]
    fn covered_by<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        chain: usize,
        work: &mut Meter<'_, Q>,
        mut covers: impl FnMut(usize, &mut Meter<'_, Q>) -> Result<bool, Failure<Q::Error>>,
    ) -> Result<bool, Failure<Q::Error>> {
        self.covered_by_with(index, chain, work, &mut NoLog, |node, work, _| {
            covers(node, work)
        })
    }
    #[cfg(test)]
    fn parent_chains<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        condition: usize,
        work: &mut Meter<'_, Q>,
        relevant: impl FnMut(&Chain) -> bool,
    ) -> Result<(), Failure<Q::Error>> {
        self.parent_chains_with(index, condition, work, &mut NoLog, relevant)
    }
}

#[cfg(test)]
impl Scratch {
    fn begin<Q: Quota + ?Sized>(
        &mut self,
        nodes: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), Failure<Q::Error>> {
        self.begin_with(nodes, work, &mut NoLog)
    }
}
