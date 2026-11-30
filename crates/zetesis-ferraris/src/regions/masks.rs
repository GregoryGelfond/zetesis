//! One owned allocation for the six disjoint knowledge masks.
//!
//! The node pair precedes the atom pair, seen snapshot and chain witnesses. Borrowing splits
//! the block once; narrowing retains six transparent Words views, with no
//! per-bit shape decoding. Allocation retains Knowledge's infallible construction
//! boundary.

use super::flag_words;
use zetesis_algebra::words::Words;

#[derive(Debug)]
pub(super) struct Masks {
    pub(super) words: Words<u64, Box<[u64]>>,
    node_words: usize,
    atom_words: usize,
}

impl Masks {
    /// Adopt the same six-mask shape after private fallible initialization.
    pub(super) fn from_storage(
        nodes: usize,
        atoms: usize,
        chains: usize,
        storage: Box<[u64]>,
    ) -> Result<Self, zetesis_algebra::Stop> {
        let node_words = flag_words(nodes);
        let atom_words = flag_words(atoms);
        let expected = Self::word_count(nodes, atoms, chains)?;
        if storage.len() != expected {
            return Err(zetesis_algebra::Stop::InvalidProgram);
        }
        Ok(Self {
            words: storage.into(),
            node_words,
            atom_words,
        })
    }

    pub(super) fn word_count(
        nodes: usize,
        atoms: usize,
        chains: usize,
    ) -> Result<usize, zetesis_algebra::Stop> {
        flag_words(nodes)
            .checked_mul(2)
            .and_then(|nodes| flag_words(atoms).checked_mul(3)?.checked_add(nodes))
            .and_then(|words| words.checked_add(flag_words(chains)))
            .ok_or(zetesis_algebra::Stop::Allocation)
    }

    pub(super) fn empty(nodes: usize, atoms: usize, chains: usize) -> Self {
        let node_words = flag_words(nodes);
        let atom_words = flag_words(atoms);
        let words = node_words
            .checked_mul(2)
            .and_then(|nodes| atom_words.checked_mul(3)?.checked_add(nodes))
            .and_then(|words| words.checked_add(flag_words(chains)))
            .expect("the six knowledge masks fit one word block");
        Self {
            words: vec![0; words].into_boxed_slice().into(),
            node_words,
            atom_words,
        }
    }

    /// The six exact, nonoverlapping spans, including unused tail bits.
    /// Safe splits check every boundary before the closure can access them.
    pub(super) fn split(&mut self) -> [Words<u64, &mut [u64]>; 6] {
        let (sure, rest) = self.words.split_at_mut(self.node_words);
        let (never, rest) = rest.split_at_mut(self.node_words);
        let (atom_sure, rest) = rest.split_at_mut(self.atom_words);
        let (atom_never, rest) = rest.split_at_mut(self.atom_words);
        let (seen, witnessed) = rest.split_at_mut(self.atom_words);
        [sure, never, atom_sure, atom_never, seen, witnessed].map(Words::new)
    }

    /// Whether a node is known, to hold or to fail.
    pub(super) fn node_known(&self, node: usize) -> bool {
        self.words.contains(node) || self.words.contains(self.node_words * 64 + node)
    }

    /// Whether an absorbing operand settled a chain's root.
    pub(super) fn witnessed(&self, chain: usize) -> bool {
        self.words
            .contains((2 * self.node_words + 3 * self.atom_words) * 64 + chain)
    }

    #[cfg(test)]
    pub(super) fn slices(&self) -> [&[u64]; 6] {
        let (sure, rest) = self.words.split_at(self.node_words);
        let (never, rest) = rest.split_at(self.node_words);
        let (atom_sure, rest) = rest.split_at(self.atom_words);
        let (atom_never, rest) = rest.split_at(self.atom_words);
        let (seen, witnessed) = rest.split_at(self.atom_words);
        [sure, never, atom_sure, atom_never, seen, witnessed]
    }
}

impl Clone for Masks {
    fn clone(&self) -> Self {
        Self {
            words: self.words.clone(),
            node_words: self.node_words,
            atom_words: self.atom_words,
        }
    }

    fn clone_from(&mut self, source: &Self) {
        self.words.clone_from(&source.words);
        self.node_words = source.node_words;
        self.atom_words = source.atom_words;
    }
}

#[cfg(test)]
mod tests;
