//! Content-order term identities at each semantic commit.
//!
//! A vocabulary tail's terms form one generation of a
//! [`crate::intern::ContentInterner`] whose content is the term's canonical
//! storage identity and whose one comparison is typed term order. Freezing the
//! generation before the tail is sealed gives every term of the sealed segment
//! a dense identity in content order (`ContentOrderInterning.IdOrderEqCompare`),
//! so two terms of one segment compare by those identities alone. A term still
//! in an unsealed tail has only a pending handle, which never leaves this
//! module: readers see no order for it and compare its contents.

use std::cmp::Ordering;

use crate::intern::{ContentInterner, ContentOrder, Frozen, Handle, Storage, Work as InternWork};

use super::control::Work;
use super::vocabulary::Vocabulary;
use super::{Failure, Fault, Read, Store, TermId, budget};
use crate::catalog::view::TermRef;

/// Typed term order over canonical terms of one writer. Content is a term's
/// order key ([`KEY`] words) and its identity word. The key is a prefix of the
/// term's preorder storage comparison: words that differ decide the order, and
/// equal keys fall back to the full typed comparison.
struct Typed<'a>(Read<'a>);

impl ContentOrder for Typed<'_> {
    fn compare(&self, _: Frozen<'_>, left: &[u32], right: &[u32]) -> Ordering {
        let order = left[..KEY].cmp(&right[..KEY]);
        if order.is_ne() || left[0] == NUMBER {
            return order;
        }
        let term = |word: u32| {
            TermRef::new(self.0, TermId::from_word(word)).expect("frozen tail term resolves")
        };
        super::super::compare::term(term(left[KEY]), term(right[KEY]))
    }
}

/// Terms of more expanded nodes than this get no identity order: a fallback
/// comparison between two keyed terms then reads at most this many nodes of
/// each, so ordering a tail stays `O(n log n)` comparisons of bounded cost even
/// for deep terms (a chain of nested tuples shares every key word). Such terms
/// keep comparing by content, as they did before identities existed.
const ORDERED_NODES: usize = 64;

use super::segments::UNORDERED;

/// Storage rank of a number; a number's key decides it completely.
const NUMBER: u32 = 1;
/// Order-key words per term.
const KEY: usize = 7;
/// A text length word that stops the key: the text continues past its prefix.
const LONG: u32 = 9;

/// A tail term's interner content: its order key, then its identity.
///
/// The key walks the term's nodes in preorder, as storage comparison does.
/// Each node gives its rank, then a number's order-preserving value, a tuple's
/// arity, or a text's first eight bytes (zero-padded, big-endian) and its
/// length capped at [`LONG`]; a function whose name fits gives its sign and
/// arity too. A capped length ends the key. Two terms whose keys agree up to a
/// word agree in every node before it, so they emit, stop or end at the same
/// words: the first differing word orders them as storage comparison does.
fn content(read: Read<'_>, identity: u32, pending: &mut Vec<TermId>) -> [u32; KEY + 1] {
    use crate::ValueNodeRef;
    let mut out = [0_u32; KEY + 1];
    out[KEY] = identity;
    let mut len = 0;
    let mut push = |word: u32, len: &mut usize| {
        if *len < KEY {
            out[*len] = word;
            *len += 1;
        }
    };
    pending.clear();
    pending.push(TermId::from_word(identity));
    'walk: while let Some(id) = pending.pop() {
        if len >= KEY {
            break;
        }
        let term = read.term(id).expect("tail term resolves");
        let descriptor = term.descriptor();
        push(
            u32::from(crate::term_order::node_storage_rank(descriptor)),
            &mut len,
        );
        let text = |text: &str, len: &mut usize, push: &mut dyn FnMut(u32, &mut usize)| {
            let mut bytes = [0_u8; 8];
            let prefix = &text.as_bytes()[..text.len().min(8)];
            bytes[..prefix.len()].copy_from_slice(prefix);
            push(
                u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
                len,
            );
            push(
                u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
                len,
            );
            let capped = u32::try_from(text.len()).map_or(LONG, |length| length.min(LONG));
            push(capped, len);
            capped < LONG
        };
        let arity = match descriptor {
            ValueNodeRef::Number(value) => {
                push(value.cast_unsigned() ^ (1 << 31), &mut len);
                0
            }
            ValueNodeRef::Symbol(name) | ValueNodeRef::String(name) => {
                if !text(name, &mut len, &mut push) {
                    break 'walk;
                }
                0
            }
            ValueNodeRef::Function { name, sign, arity } => {
                if !text(name, &mut len, &mut push) {
                    break 'walk;
                }
                push(u32::from(sign == crate::Sign::Negative), &mut len);
                push(u32::try_from(arity).unwrap_or(u32::MAX), &mut len);
                arity
            }
            ValueNodeRef::Tuple { arity } => {
                push(u32::try_from(arity).unwrap_or(u32::MAX), &mut len);
                arity
            }
            ValueNodeRef::Infimum | ValueNodeRef::Supremum => 0,
        };
        for index in (0..arity.min(KEY)).rev() {
            pending.push(term.child(index).expect("compound child resolves"));
        }
    }
    out
}

impl Store {
    /// [`Self::order_terms_with`] under a caller's work boundary.
    #[cfg(test)]
    pub(crate) fn order_terms<E>(
        &mut self,
        mut before: impl FnMut() -> Result<(), E>,
    ) -> Result<(), Failure<E>> {
        self.order_terms_with(&mut Work::new(&mut before))
    }

    /// Order the tail with independent, uncharged control observations.
    pub(crate) fn order_terms_controlled<E>(
        &mut self,
        before: &mut dyn FnMut() -> Result<(), E>,
        poll: &mut dyn FnMut() -> Result<(), E>,
    ) -> Result<(), Failure<E>> {
        self.order_terms_with(&mut Work::controlled(before, poll))
    }

    /// Give the unsealed vocabulary tail's terms their content-order
    /// identities. A no-op for a frozen vocabulary, an empty tail or a tail
    /// already ordered. Source buffers and the native interner receive disjoint
    /// portions of the existing byte allowance. Native operations are admitted
    /// individually before execution. A controlled
    /// commit supplies independent cancellation observations through uncharged
    /// comparisons, copies and preparation. Accepted work remains charged when
    /// a later native operation refuses; no aggregate debit is replayed.
    pub(super) fn order_terms_with<E>(&mut self, work: &mut Work<'_, E>) -> Result<(), Failure<E>> {
        let Vocabulary::Growing(growing) = &self.vocabulary else {
            return Ok(());
        };
        let tail = &growing.tail;
        let count = tail.terms.kinds.len();
        if count == 0 || tail.order.len() == count {
            return Ok(());
        }
        let start = tail.start.terms;
        let mut operation = OrderingPeak {
            budget: self.budget.clone(),
            store: self,
        };
        let order = build_order(
            Read::Writer(&*operation.store),
            start,
            count,
            &mut operation.budget,
            work,
        )?;
        // The old order, if any, stayed live throughout the operation.
        let before = budget::capacity(&operation.store.vocabulary.admitted_growing().tail.order);
        operation
            .store
            .budget
            .observed(before, budget::capacity(&order))?;
        operation.store.vocabulary.admitted_growing().tail.order = order;
        Ok(())
    }
}

/// Preserve every completed reservation's peak, including on callback unwind.
struct OrderingPeak<'a> {
    store: &'a mut Store,
    budget: budget::Budget,
}

impl Drop for OrderingPeak<'_> {
    fn drop(&mut self) {
        self.store.budget.peak = self.store.budget.peak.max(self.budget.peak);
    }
}

/// The interner has one disjoint remainder of the operation's allowance.
/// The account survives every constructor/freeze refusal and settles on unwind.
struct InternPeak<'a> {
    budget: &'a mut budget::Budget,
    storage: Storage,
    outside: u128,
}

impl Drop for InternPeak<'_> {
    fn drop(&mut self) {
        self.budget.peak = self
            .budget
            .peak
            .max(self.outside + self.storage.peak_bytes());
    }
}

fn build_order<E>(
    read: Read<'_>,
    start: usize,
    count: usize,
    budget: &mut budget::Budget,
    work: &mut Work<'_, E>,
) -> Result<Vec<u32>, Failure<E>> {
    work.step()?;
    work.poll()?;
    let mut handles = Vec::new();
    let mut pending = Vec::new();
    let mut order = Vec::new();
    // At most KEY descriptors are read, each adding at most KEY children.
    // This capacity bound prevents hidden growth while constructing a key.
    let prefix_stack = 1 + KEY * KEY;
    budget::reserve(&mut handles, count, budget)?;
    budget::reserve(&mut pending, prefix_stack, budget)?;
    budget::reserve(&mut order, count, budget)?;
    let outside = budget.used;
    let remaining = budget.limit as u128 - outside;
    let remaining = usize::try_from(remaining).map_err(|_| Fault::Overflow)?;
    let storage = Storage::new(remaining).map_err(|error| refusal(error, outside, budget.limit))?;
    let receipt = InternPeak {
        budget,
        storage,
        outside,
    };
    let mut tally = InternWork::default();
    let failed = |error| match error {
        crate::intern::ControlledFailure::Native(error) => {
            Failure::Storage(refusal(error, outside, receipt.budget.limit))
        }
        crate::intern::ControlledFailure::Control(error) => error,
    };
    (|| {
        let mut interner = ContentInterner::in_storage(Typed(read), receipt.storage.clone())
            .map_err(|error| refusal(error, outside, receipt.budget.limit))?;
        for local in 0..count {
            work.poll()?;
            let identity = u32::try_from(start + local).map_err(|_| Fault::IdExhausted)?;
            let term = read
                .term(TermId::from_word(identity))
                .expect("tail term resolves");
            handles.push(if term.expanded_nodes() > ORDERED_NODES {
                None
            } else {
                Some(
                    interner
                        .intern_controlled(&content(read, identity, &mut pending), work, &mut tally)
                        .map_err(&failed)?,
                )
            });
        }
        let generation = interner
            .freeze_controlled(work, &mut tally)
            .map_err(&failed)?;
        let base = generation.base();
        for (index, handle) in handles.into_iter().enumerate() {
            if index.is_multiple_of(
                usize::try_from(zetesis_algebra::POLL_INTERVAL)
                    .expect("the polling interval fits every supported pointer width"),
            ) {
                work.poll()?;
            }
            order.push(match handle {
                Some(handle) => {
                    debug_assert!(matches!(handle, Handle::Pending(_)));
                    let id = generation.finalize(handle).index() - base;
                    u32::try_from(id)
                        .ok()
                        .filter(|&id| id != UNORDERED)
                        .ok_or(Fault::IdExhausted)?
                }
                None => UNORDERED,
            });
        }
        Ok::<_, Failure<E>>(order)
    })()
}

fn refusal(refusal: crate::intern::Refusal, outside: u128, limit: usize) -> Fault {
    match refusal {
        crate::intern::Refusal::Exhausted => Fault::IdExhausted,
        crate::intern::Refusal::Allocation => Fault::Allocation,
        crate::intern::Refusal::Storage { required, .. } => Fault::Storage {
            required: outside + required,
            limit,
        },
    }
}

#[cfg(test)]
mod tests;
