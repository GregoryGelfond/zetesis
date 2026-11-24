//! Regions of candidates over a formula theory, narrowed by its readings.
//!
//! A region (`zetesis_algebra::region::Region`) holds some atoms in, cuts some
//! out and leaves the rest open; here it decides over the theory's atoms. A
//! formula has two readings under a region: it is *sure* when every seed of
//! the region satisfies it and *never* when no seed does, with a held atom
//! sure, a cut atom never, and the connectives combining the readings as
//! the closure route's definite and possible gates do (`FormulaBounds.read`).
//! The readings are what the knowledge below means: a node known to hold
//! is sure, and a node known never is never.
//!
//! One narrowing closes, to a fixed point, what every candidate of the
//! region must make of each node and each atom: known to hold, known to
//! fail, or open. The rules are sound for stable models. Every root is
//! known to hold and falsum to fail; a node learns from its operands as
//! the connective dictates, and teaches its operands what its own
//! knowledge leaves them, a conjunction known to hold both operands, a
//! disjunction known to hold with one operand failing the other, an
//! implication known to hold its consequent when its antecedent holds and
//! the failure of its antecedent when its consequent fails, and the duals
//! for a node known to fail; an atom node and its atom know the same,
//! so a node shared by several parents is known once for all of them.
//! A maximal tree of one connective, a clause or a body, is read as one
//! node over its operands with the n-ary rules (`FormulaChains`), so a
//! decision costs one step per occurrence of its atom.
//! This is unit propagation over a clause form of the theory, read on the
//! theory itself (`FormulaBounds.Known`, `known_sound`). In the producer
//! fragment of the support restriction, an atom none of whose producers
//! can support it, each having a body known to fail or another head known
//! to hold, is known to fail (`unsupported_cut`), and an atom known to
//! hold with exactly one producer able to support it forces that
//! producer's body (`sole_support_forces`). Once ordinary propagation drains,
//! a possible-foundedness closure can cut positive cycles without an external
//! seed. It relaxes nonpositive bodies, retains every uncut disjunctive head,
//! and never treats held atoms as seeds (`founded`). A node or atom known both to
//! hold and to fail refutes the region. The open atoms known are then
//! held or cut.
//!
//! Meter is charged per node read, root test, producer check and threshold row
//! or relation visit, and residual coefficient or Euclidean step,
//! against `RegionLimits`, and control is polled once per narrowing. Metered
//! entry points instead acquire each permit from the caller's quota, which can
//! also poll control, and retain the admitted prefix on every returned failure.

use std::collections::BTreeSet;
use std::marker::PhantomData;
use std::mem::size_of;
use std::num::NonZeroUsize;
use std::sync::OnceLock;

use zetesis_algebra::region::{Narrowing, Region};
use zetesis_algebra::{
    AnswerSetsSought, Cancellation, Class, Countermodels, Failure, Meter, Metered, Quota, Stop,
    words::Words,
};

use crate::{FormulaView, NodeView, Theory};

mod adjacency;
mod arithmetic;
mod circular;
pub use arithmetic::ParityKnowledge;
pub use arithmetic::{
    ArithmeticAttempt, CardinalityKnowledge, CardinalityStatistics, CardinalitySystem, ClosedQuery,
    FrozenPreparation, FrozenPreparationAttempt, FrozenPreparationLimits,
    FrozenPreparationStatistics, ParityStatistics, ParitySystem, PreparationAttempt,
    PreparationError, PreparationLimits, PreparationStatus, PreparationWork, RootImageStatistics,
    RootPreparation,
};
mod context;
use context::{Context, LearningAccess, ReadingClass};
mod counters;
mod extrema;
mod founded;
mod ledger;
pub use ledger::{ConflictCore, LearningClass, LearningLimits, LearningOwner, LearningStore};
mod generators;
pub use generators::{
    GeneratorOrder, GeneratorOrderAttempt, GeneratorOrderError, GeneratorOrderLimits,
};
mod masks;
mod preference;
pub(crate) mod small;
mod support;
mod thresholds;
mod reason_hooks;
mod reasons;
mod used_reset;
mod used_capture;
mod witnesses;
use adjacency::Adjacency;
use counters::{Count, Counters, compact_fits};
use masks::Masks;

/// The work ceiling of one narrowing, and of producer extraction. Every
/// propagation event reads at least one node or threshold row, so the work
/// bounds the events too.
#[derive(Clone, Copy, Debug)]
pub struct RegionLimits {
    /// Charged node reads, root tests, producer checks and threshold operations.
    pub max_work: u64,
}
impl Default for RegionLimits {
    fn default() -> Self {
        Self {
            max_work: 100_000_000,
        }
    }
}

/// One rule-shaped root: its body node, or none for a fact, and its head
/// atoms; a choice head supports its atom whenever its body can hold.
#[derive(Clone, Debug)]
struct Producer {
    body: Option<usize>,
    heads: Vec<usize>,
    choice: bool,
}

/// The marks of a subject that ranks no atom as a choice.
static NO_CHOICES: ChoiceHeads = ChoiceHeads {
    words: Words::new(Vec::new()),
};

/// A theory read for its candidates, with the producers of its support
/// fragment when the support cut applies: what original narrowing reads.
#[derive(Clone, Copy, Debug)]
pub struct OriginalSubject<'a> {
    theory: &'a Theory,
    producers: Option<&'a Producers>,
    choices: &'a ChoiceHeads,
    generator_order: Option<&'a GeneratorOrder>,
    learning: Option<&'a LearningOwner>,
}

impl<'a> OriginalSubject<'a> {
    /// The candidates of `theory`, cut by `producers`' support when given.
    /// A narrowing that selects its own split ranks no atom as a choice.
    #[must_use]
    pub const fn new(theory: &'a Theory, producers: Option<&'a Producers>) -> Self {
        Self {
            theory,
            producers,
            choices: &NO_CHOICES,
            generator_order: None,
            learning: None,
        }
    }

    /// `owner`'s carrier: the candidates of the owner's theory, cut by
    /// `producers`' support when given, as the one subject of a walk that
    /// matches and captures learned rows. A walk makes only its candidate
    /// tree's original subject a carrier; restrictions, bounds and frozen
    /// queries are never carriers. The subject reads the owner's own theory,
    /// so every row it learns belongs to the owner's class.
    #[must_use]
    pub const fn carrier(owner: &'a LearningOwner, producers: Option<&'a Producers>) -> Self {
        Self::carrier_for(owner, &owner.theory, producers)
    }

    /// A carrier that matches and captures `owner`'s class while reading
    /// `theory`. The theory-class owner reads its own theory; a bound-class
    /// owner reads the bound restriction, which must use the original
    /// semantic atom index.
    #[must_use]
    pub const fn carrier_for(
        owner: &'a LearningOwner,
        theory: &'a Theory,
        producers: Option<&'a Producers>,
    ) -> Self {
        Self {
            theory,
            producers,
            choices: &NO_CHOICES,
            generator_order: None,
            learning: Some(owner),
        }
    }

    /// The same subject, whose own split selection ranks `choices` first, as
    /// [`Knowledge::preferred_atom_reserved`] describes.
    #[must_use]
    pub const fn with_choices(self, choices: &'a ChoiceHeads) -> Self {
        Self { choices, ..self }
    }

    /// The same original subject with a prepared generator preference. The
    /// order must belong to this exact theory; selection refuses an unrelated
    /// owner before reading its ranks. Propagation and reduct membership are
    /// unchanged. Frozen subjects never carry this candidate preference.
    #[must_use]
    pub const fn with_generator_order(self, order: Option<&'a GeneratorOrder>) -> Self {
        Self {
            generator_order: order,
            ..self
        }
    }

    /// Optional immutable generator precedence for this original theory.
    #[must_use]
    pub const fn generator_order(&self) -> Option<&'a GeneratorOrder> {
        self.generator_order
    }

    /// Narrow a generally closed original region under an explicit work ceiling.
    /// The outcome retains its admitted work even on cancellation or refusal.
    /// The region must be closed by general narrowing of this same subject.
    /// Learned/probed paths also read restrictions and bounds through guards;
    /// their atoms must use the original theory's semantic index.
    /// `Open` does not certify a model: a local search allowance may be spent.
    /// Shape/encoding, propagation, reasoning and enumeration visits consume the
    /// work ceiling. Global work, allocation and control refusals are errors.
    pub fn narrow_small(
        &self,
        region: &Region,
        scratch: &mut NarrowingScratch,
        restrictions: &[&Theory],
        limits: RegionLimits,
        cancellation: &Cancellation,
    ) -> Metered<small::SmallNarrowing, Stop> {
        cancellation.metered(limits.max_work, |work| {
            self.narrow_small_reserved(region, scratch, restrictions, cancellation, work)
                .result
                .map_err(Failure::into_stop)
        })
    }

    /// Narrow using the caller's existing work account. Unused permits are
    /// refunded on every returned outcome; typed refusals are preserved.
    /// The reserved meter's quota owns cancellation/deadline polling at refills;
    /// this boundary also polls on entry and before publishing a successful result.
    /// An interrupted encoding or search is discarded before scratch reuse.
    /// `charged` counts only this call's admitted visits; earlier meter charges
    /// are excluded. This reads the same necessary conditions as `narrow_small`.
    pub fn narrow_small_reserved<Q: Quota + ?Sized>(
        &self,
        region: &Region,
        scratch: &mut NarrowingScratch,
        restrictions: &[&Theory],
        cancellation: &Cancellation,
        work: &mut Meter<'_, Q>,
    ) -> Metered<small::SmallNarrowing, Failure<Q::Error>> {
        scratch.small_scratch().narrow(
            self.theory,
            self.producers,
            restrictions,
            region,
            cancellation,
            work,
        )
    }

    /// The theory read.
    #[must_use]
    pub const fn theory(&self) -> &'a Theory {
        self.theory
    }

    /// The choice heads a split ranks first; empty unless given.
    #[must_use]
    pub const fn choices(&self) -> &'a ChoiceHeads {
        self.choices
    }
}

/// A theory read as a candidate's reduct: a node false in `truth`, the
/// candidate's truth of every node, reads as falsum (`FerrarisMask`). What
/// frozen narrowing reads.
#[derive(Clone, Copy, Debug)]
pub struct FrozenSubject<'a> {
    theory: &'a Theory,
    truth: &'a [bool],
}

impl<'a> FrozenSubject<'a> {
    /// The reduct of `theory` under the candidate whose node truth is `truth`.
    #[must_use]
    pub const fn new(theory: &'a Theory, truth: &'a [bool]) -> Self {
        Self { theory, truth }
    }

    /// The theory read.
    #[must_use]
    pub const fn theory(&self) -> &'a Theory {
        self.theory
    }

    /// The candidate's truth of every node.
    #[must_use]
    pub const fn truth(&self) -> &'a [bool] {
        self.truth
    }
}

/// The producers of a theory in the support fragment, by head atom.
/// Retains the exact admitted theory through one shared handle; cloning the
/// inventory preserves that identity without copying the theory's storage.
#[derive(Clone, Debug)]
pub struct Producers {
    /// Bound only after every root has been covered and the incidence maps built.
    owner: Theory,
    rules: Vec<Producer>,
    by_head: Adjacency,
    /// The producers whose body is this node.
    by_body: Adjacency,
    /// One mark per producer that cannot support its head: see [`circular`].
    circular: Words<u64>,
    /// Some producer is marked circular.
    any_circular: bool,
    /// Some extracted producer has at least two distinct heads. When false, holding a
    /// head cannot invalidate any other head's support.
    has_competing_heads: bool,
    /// Some extracted producer is an atomic choice.
    has_choice_heads: bool,
    /// A once-completed cycle test over the same original positive incidences.
    /// Failed preparation leaves this unset; concurrent successful tests agree.
    founded_cycles: OnceLock<bool>,
}

impl Producers {
    /// Whether this complete inventory was extracted from this exact admission.
    fn belongs_to(&self, theory: &Theory) -> bool {
        self.owner.same_instance(theory)
    }

    /// Whether the support cut and the positive-dependency test leave this
    /// producer out: its body requires its own sole head, or an atom derived
    /// only through that head.
    fn circular(&self, producer: usize) -> bool {
        self.circular.contains(producer)
    }

    /// Whether any producer is marked circular. Without one, every reader of
    /// the inventory behaves exactly as it does without marks.
    const fn any_circular(&self) -> bool {
        self.any_circular
    }

    /// Mark the circular producers within `allowance` visits and return the
    /// visits charged, observing control at the meter's cadence. A marking
    /// that exhausts its allowance leaves every producer unmarked, which is
    /// the inventory as it was before producers were marked: sound, and only
    /// weaker in what the support cut and the cycle test can skip.
    ///
    /// # Errors
    /// A requested stop, an allocation refusal of the marking's storage, or
    /// an invalid node. An exhausted allowance is not an error.
    fn mark(
        &mut self,
        theory: &Theory,
        allowance: u64,
        cancellation: &Cancellation,
    ) -> Result<u64, Stop> {
        let metered = cancellation.metered(allowance, |work| {
            circular::mark(theory, &self.rules, &self.by_head, &self.by_body, work)
        });
        match metered.result {
            Ok((marks, any)) => {
                self.circular = marks;
                self.any_circular = any;
            }
            Err(failure) => match failure.into_stop() {
                Stop::WorkLimit => {}
                stop => return Err(stop),
            },
        }
        Ok(metered.charged)
    }
}

/// The marking pass may spend this many times the visits of the extraction
/// it follows, which counts a conjunction once where the pass reads each
/// operand: wide bodies and shared ones (see [`circular`]) exhaust the
/// share. The 288 programs measured spent 0.4 to 1.4 times those visits.
const MARKING_SHARE: u64 = 4;

/// The atoms that head an atomic choice root of a theory, `a ∨ ¬a` standing
/// alone or as an implication's consequent. A mark records that the theory
/// chooses the atom, not that no other rule derives it. The default marks no
/// atom.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChoiceHeads {
    /// One bit per atom of the theory's universe.
    words: Words<u64>,
}

impl ChoiceHeads {
    /// Whether `atom` heads an atomic choice root; false for any atom outside
    /// the universe the marks were taken over.
    #[must_use]
    pub fn contains(&self, atom: usize) -> bool {
        atom / 64 < self.words.len() && self.words.contains(atom)
    }

    /// Choices dominate every degree score. Visit only the open choices when
    /// any remain; otherwise visit every open atom. Either way the atoms come
    /// ascending, read a mask word at a time from the existing packed masks,
    /// with no per-region selection storage; `visit`'s first error ends the
    /// walk and is returned.
    fn try_for_each_eligible<E>(
        &self,
        region: &Region,
        mut visit: impl FnMut(usize) -> Result<(), E>,
    ) -> Result<(), E> {
        let words = region.mask_words();
        let choice = |word: usize| self.words.get(word).copied().unwrap_or(0);
        let choosing = (0..words).any(|word| region.open_word(word, choice(word)) != 0);
        for word in 0..words {
            let open = region.open_word(word, if choosing { choice(word) } else { u64::MAX });
            for bit in Words::<u64>::bits(open) {
                visit(word * 64 + bit)?;
            }
        }
        Ok(())
    }
}

/// The outcome of extracting a theory's producers.
#[derive(Clone, Debug)]
pub struct Extraction {
    /// The producers, or none when a root lies outside the fragment.
    pub producers: Option<Producers>,
    /// The heads of the theory's atomic choice roots, whether or not every
    /// root lies in the fragment.
    pub choice_heads: ChoiceHeads,
    /// Charged node and root visits, the same for a declined extraction,
    /// and the visits of the pass that marks circular producers.
    pub work: u64,
}

/// Extract the producers when every root is an implication, or a bare head,
/// whose head is a disjunction of atoms with falsum, an atomic choice, or
/// falsum: the fragment `DisjunctiveSupport.Covered` names, with a fact's
/// head standing alone. No producers when a root lies outside it, in which
/// case the support rule does not apply. The heads of atomic choice roots are
/// marked for every theory, in one more charged visit per root.
///
/// The producers that cannot support their head, the circular ones, are
/// then marked. That pass may spend what `limits.max_work` leaves after the
/// extraction, and at most four times the extraction's own visits. A marking
/// that would exceed either marks nothing: the inventory is complete without
/// marks, and every reader then treats each producer as a possible support.
/// The extraction therefore stops for want of work exactly where it would
/// with no marking, and the reported work never exceeds `limits.max_work`.
///
/// # Errors
/// Returns the stop when extraction exceeds `limits.max_work`, control stops,
/// before the extraction or during the marking, or compact-adjacency storage,
/// the mark words or the marking's transient storage cannot be represented or
/// reserved. Other extraction storage retains its existing infallible
/// allocation behavior.
pub fn producers(
    theory: &Theory,
    limits: RegionLimits,
    cancellation: &Cancellation,
) -> Result<Extraction, Stop> {
    extraction(theory, limits, cancellation, true)
}

/// The same extraction with no producer marked circular: the inventory the
/// founded closure's and the founded collector's own tests read, in which
/// every producer may support its head and every positive loop stays a cycle.
#[cfg(test)]
pub(crate) fn unmarked_producers(
    theory: &Theory,
    limits: RegionLimits,
    cancellation: &Cancellation,
) -> Result<Extraction, Stop> {
    extraction(theory, limits, cancellation, false)
}

fn extraction(
    theory: &Theory,
    limits: RegionLimits,
    cancellation: &Cancellation,
    marked: bool,
) -> Result<Extraction, Stop> {
    cancellation.poll()?;
    let mut work = Meter::local(limits.max_work);
    let choice_heads = choice_heads(theory, &mut work).map_err(Failure::into_stop)?;
    let mut producers = extract(theory, &mut work).map_err(Failure::into_stop)?;
    let mut charged = work.charged();
    if marked && let Some(inventory) = producers.as_mut() {
        let allowance = work.remaining().min(charged.saturating_mul(MARKING_SHARE));
        // At most what the ceiling leaves, so the sum stays within it.
        charged += inventory.mark(theory, allowance, cancellation)?;
    }
    Ok(Extraction {
        producers,
        choice_heads,
        work: charged,
    })
}

/// Mark the head of every atomic choice root, one charged visit per root.
fn choice_heads<Q: Quota + ?Sized>(
    theory: &Theory,
    work: &mut Meter<'_, Q>,
) -> Result<ChoiceHeads, Failure<Q::Error>> {
    let nodes = theory.view();
    let mut words = Words::<u64>::new(vec![0; flag_words(theory.atom_count())]);
    for &root in theory.roots() {
        work.tick()?;
        let head = match nodes.node(root).map_err(|_| Stop::InvalidProgram)? {
            NodeView::Implies(_, head) => head,
            _ => root,
        };
        if let Some(atom) = crate::atomic_choice::atom(theory, head) {
            words.insert(atom);
        }
    }
    Ok(ChoiceHeads { words })
}

fn ordinary_operands<Q: Quota + ?Sized>(
    operands: &[usize],
    ordinary: &[bool],
    work: &mut Meter<'_, Q>,
) -> Result<bool, Failure<Q::Error>> {
    let mut all = true;
    for &child in operands {
        work.tick()?;
        all &= ordinary[child];
    }
    Ok(all)
}

/// The inventory with no producer marked.
fn extract<Q: Quota + ?Sized>(
    theory: &Theory,
    work: &mut Meter<'_, Q>,
) -> Result<Option<Producers>, Failure<Q::Error>> {
    let nodes = theory.view();
    let mut ordinary = Vec::with_capacity(nodes.len());
    for index in 0..nodes.len() {
        work.tick()?;
        ordinary.push(match nodes.node(index).map_err(|_| Stop::InvalidProgram)? {
            NodeView::Atom(_) | NodeView::False => true,
            NodeView::Or(operands) => ordinary_operands(operands, &ordinary, work)?,
            _ => false,
        });
    }
    let mut rules = Vec::new();
    let mut has_competing_heads = false;
    let mut has_choice_heads = false;
    for &root in theory.roots() {
        work.tick()?;
        let (body, head) = match nodes.node(root).map_err(|_| Stop::InvalidProgram)? {
            NodeView::Implies(body, head) => (Some(body), head),
            _ => (None, root),
        };
        if matches!(
            nodes.node(head).map_err(|_| Stop::InvalidProgram)?,
            NodeView::False
        ) {
            continue;
        }
        let (heads, choice) = if ordinary[head] {
            let mut heads = BTreeSet::new();
            let mut stack = vec![head];
            while let Some(node) = stack.pop() {
                work.tick()?;
                match nodes.node(node).map_err(|_| Stop::InvalidProgram)? {
                    NodeView::Atom(atom) => {
                        heads.insert(atom);
                    }
                    NodeView::Or(operands) => {
                        for &child in operands {
                            work.tick()?;
                            stack.push(child);
                        }
                    }
                    _ => {}
                }
            }
            (heads.into_iter().collect::<Vec<_>>(), false)
        } else if let Some(atom) = crate::atomic_choice::atom(theory, head) {
            (vec![atom], true)
        } else {
            return Ok(None);
        };
        has_competing_heads |= heads.len() > 1;
        has_choice_heads |= choice;
        rules.push(Producer {
            body,
            heads,
            choice,
        });
    }
    let by_head = Adjacency::build(
        theory.atom_count(),
        rules
            .iter()
            .enumerate()
            .flat_map(|(index, producer)| producer.heads.iter().map(move |&atom| (atom, index))),
    )?;
    let by_body = Adjacency::build(
        nodes.len(),
        rules
            .iter()
            .enumerate()
            .filter_map(|(index, producer)| producer.body.map(|body| (body, index))),
    )?;
    let circular = circular::none(rules.len())?;
    Ok(Some(Producers {
        owner: theory.clone(),
        rules,
        by_head,
        by_body,
        circular,
        any_circular: false,
        has_competing_heads,
        has_choice_heads,
        founded_cycles: OnceLock::new(),
    }))
}

/// Bounded reuse of conditional deductions from completed possible support.
/// All reads are also included in [`NarrowingStatistics::work`]. Counts describe
/// this narrowing, including an interrupted prefix, rather than retained state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SupportExplanationStatistics {
    /// Completed support passes for which an explanation was requested.
    pub attempts: u64,
    /// Distinct complete explanations retained by the worker.
    pub certified: u64,
    /// Matching explanations that changed or refuted a region.
    pub matched: u64,
    /// Previously open atoms excluded by matching explanations.
    pub cut: u64,
    /// Open conditions forced opposite when a certified output is held.
    pub forced: u64,
    /// Regions refuted by a held atom in a matching unsupported set.
    pub refuted: u64,
    /// Capture attempts that supplied no new bounded explanation.
    pub declined: u64,
    /// Capture, deduplication and matching reads, including refused prefixes.
    pub work: u64,
    /// Maximum single-worker ledger and capture workspace bytes observed.
    /// This is not total solver memory or a sum across workers.
    pub peak_bytes: u128,
}

impl SupportExplanationStatistics {
    /// Combine two snapshots. Peak bytes take the larger observation;
    /// the other fields sum and overflow as `None`.
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        Some(Self {
            attempts: self.attempts.checked_add(other.attempts)?,
            certified: self.certified.checked_add(other.certified)?,
            matched: self.matched.checked_add(other.matched)?,
            cut: self.cut.checked_add(other.cut)?,
            forced: self.forced.checked_add(other.forced)?,
            refuted: self.refuted.checked_add(other.refuted)?,
            declined: self.declined.checked_add(other.declined)?,
            work: self.work.checked_add(other.work)?,
            peak_bytes: self.peak_bytes.max(other.peak_bytes),
        })
    }
}

/// Capture and retention counts of the refuted-region conflict source.
/// Matching hits of those rows still use [`SupportExplanationStatistics`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConflictLearningStatistics {
    /// Refuted carrier regions for which a conflict capture was attempted.
    pub attempts: u64,
    /// Distinct conflict rows retained by the worker.
    pub certified: u64,
    /// Attempts that supplied no new bounded conflict row.
    pub declined: u64,
    /// Decided literals dropped by minimization, across attempts.
    pub shrunk: u64,
}

impl ConflictLearningStatistics {
    /// Combine two snapshots. Fields sum and overflow as `None`.
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        Some(Self {
            attempts: self.attempts.checked_add(other.attempts)?,
            certified: self.certified.checked_add(other.certified)?,
            declined: self.declined.checked_add(other.declined)?,
            shrunk: self.shrunk.checked_add(other.shrunk)?,
        })
    }
}

/// Capture and retention counts of the objective-bound source.
/// Matching hits of those rows still use [`SupportExplanationStatistics`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct BoundLearningStatistics {
    /// Bound-carrier refutations for which a bound capture was attempted.
    pub attempts: u64,
    /// Distinct bound rows retained by the worker.
    pub certified: u64,
    /// Attempts that supplied no new bounded bound-class row.
    pub declined: u64,
    /// Decided literals dropped by minimization, across attempts.
    pub shrunk: u64,
}

impl BoundLearningStatistics {
    /// Combine two snapshots. Fields sum and overflow as `None`.
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        Some(Self {
            attempts: self.attempts.checked_add(other.attempts)?,
            certified: self.certified.checked_add(other.certified)?,
            declined: self.declined.checked_add(other.declined)?,
            shrunk: self.shrunk.checked_add(other.shrunk)?,
        })
    }
}

/// Worker-ledger occupancy of the two learning classes, reported as
/// statistics, not as a receipt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct LearningOccupancy {
    /// Theory-class rows on the worker at the snapshot.
    pub theory_rows: u64,
    /// Bound-class rows on the worker at the snapshot.
    pub bound_rows: u64,
    /// Rows evicted from either class ledger over this worker's life.
    pub evicted: u64,
    /// Peak retained-plus-capture bytes of either class ledger on this worker.
    pub peak_bytes: u128,
}

impl LearningOccupancy {
    /// Combine two snapshots. Row and peak-byte fields take the larger
    /// observation; evictions sum and overflow as `None`.
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        Some(Self {
            theory_rows: self.theory_rows.max(other.theory_rows),
            bound_rows: self.bound_rows.max(other.bound_rows),
            evicted: self.evicted.checked_add(other.evicted)?,
            peak_bytes: self.peak_bytes.max(other.peak_bytes),
        })
    }
}

/// The work one narrowing charged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct NarrowingStatistics {
    /// Charged node reads, root tests, producer checks and threshold operations.
    pub work: u64,
    /// Producer rechecks, included in `work`, including a refused prefix.
    pub support_work: u64,
    /// Possible-foundedness preparation, closure and publication, included in
    /// `work`. Reusing a completed closure charges no work here.
    pub founded_work: u64,
    /// Conditional support deductions, included in the total reading work.
    pub support_explanations: SupportExplanationStatistics,
    /// Refuted-region conflict capture, not included in support explanations.
    pub conflict_explanations: ConflictLearningStatistics,
    /// Objective-bound capture, not included in support explanations.
    pub bound_explanations: BoundLearningStatistics,
    /// Occupancy of this worker's theory-class and bound-class ledgers.
    pub learning_occupancy: LearningOccupancy,
    /// Propagation events: nodes and atoms learned and their neighbours
    /// revisited, atoms whose support was rechecked, and threshold rows whose
    /// residual divisibility or changed requirements were checked.
    pub propagations: u64,
    /// Atoms held by the narrowing.
    pub held: u64,
    /// Atoms cut by the narrowing.
    pub cut: u64,
}

/// One narrowing's verdict or original quota/control failure, with the
/// admitted work prefix on either outcome. A failed attempt leaves sound but
/// partially closed knowledge and region state; both must be abandoned.
#[derive(Debug)]
#[must_use = "inspect the narrowing result before using the region or knowledge"]
pub struct NarrowingAttempt<E = Stop> {
    /// Complete narrowing or the unchanged failure supplied by its quota.
    pub result: Result<Narrowing, E>,
    /// Charged reads and propagation progress, including a failed prefix.
    pub statistics: NarrowingStatistics,
    /// A completed split preference, to be installed in the caller's walk entry.
    /// Propagation-only attempts, refutations and failures return `None`; no
    /// previously retained entry preference is cleared by that absence.
    pub preferred: Option<usize>,
}

/// One split-selection result and its charged reads, including a refused
/// prefix. A selection changes neither the region nor its closed knowledge.
#[derive(Debug)]
pub struct PreferenceAttempt<E = Stop> {
    /// The open atom to split on, ranked by the producing selector:
    /// [`Knowledge::preferred_atom_reserved`] or
    /// [`Knowledge::preferred_atom_with_secondary_reserved`], or
    /// [`GeneratorOrder::preferred_atom_reserved`]. No atom is selected when
    /// the region is decided.
    pub result: Result<Option<usize>, E>,
    /// Charged ranking reads, including a refused prefix. The producing selector
    /// reads component ranks or unknown-parent counts once per eligible atom;
    /// secondary counts are read only to distinguish primary ties, at most once
    /// per eligible atom. Where the region has shortened a chain, a generator
    /// order reads its eligible atoms a second time, and either selector reads
    /// the parents of each atom it scores.
    pub work: u64,
}

/// The largest work grant requested by one narrowing refill.
/// This is the common meter's polling/reservation batch.
pub const NARROWING_BATCH: u64 = zetesis_algebra::POLL_INTERVAL;

/// The shape of a theory a narrowing walks: each maximal tree of one
/// connective read as one node, a *chain*, with its operands; the parents
/// of each node that is not inside a chain, an implication or a chain root
/// reading it as an operand; the nodes carrying each atom; and the atoms
/// among each node's operands. Built once per theory from its nodes. The three
/// immutable incidence maps store ordered rows as offsets
/// into contiguous entry vectors, retaining every occurrence already chosen by
/// chain formation. Chain formation and compaction use linear construction
/// passes, visiting each chain interior once when collecting its leaves.
///
/// A node is absorbed into its parent's chain when it has that one parent,
/// the same connective, and is not a root of the theory; every other
/// conjunction or disjunction is the root of its own chain, of two operands
/// at least. An absorbed node has no knowledge of its own: the chain's
/// readings are the n-ary readings of its operands (`FormulaChains`), and
/// a node false under a frozen mask is either an operand, which fails, or
/// an absorbed node whose operands all fail (disjunction) or one of which
/// fails (conjunction), so the operands' masks already read it.
#[derive(Clone, Debug)]
pub struct Narrower {
    parents: Adjacency,
    atom_nodes: Adjacency,
    chains: Vec<Chain>,
    /// The chain a node roots, stored one-based so absence needs no extra word.
    chain_of: Vec<Option<NonZeroUsize>>,
    /// Whether a node is inside a chain, with no knowledge of its own.
    absorbed: Vec<bool>,
    /// The atoms among a node's operands, for the split ranking.
    atom_operands: Adjacency,
    /// Largest chain length or initial per-atom parent-occurrence count.
    counter_bound: usize,
    thresholds: thresholds::Thresholds,
    extrema: extrema::Extrema,
    equal_extrema: extrema::EqualWitnesses,
    /// Roles in shared same-connective edges; empty when no such edge exists.
    witness_chains: Vec<u8>,
    /// Logical indexing visits: each native node and operand occurrence.
    work: u64,
}

/// A maximal tree of one connective, read as one node over its operands.
#[derive(Clone, Debug)]
struct Chain {
    disjunction: bool,
    root: usize,
    /// The leaves, distinct nodes, in operand order.
    operands: ChainOperands,
}

/// Ordinary chains own their leaves; ordinal cuts borrow a prepared row column.
/// This is an index view, never another formula or authoritative tuple store.
#[derive(Clone, Debug)]
enum ChainOperands {
    Owned(Vec<usize>),
    Ordinal { column: usize, length: usize },
}

impl Chain {
    // Hot in the narrowing's closure; the hint measured to pay.
    #[inline]
    fn leaves<'a>(&'a self, extrema: &'a extrema::Extrema) -> &'a [usize] {
        match &self.operands {
            ChainOperands::Owned(values) => values,
            ChainOperands::Ordinal { column, length } => extrema.leaves(*column, *length),
        }
    }

    fn ordinal(&self) -> bool {
        matches!(self.operands, ChainOperands::Ordinal { .. })
    }

    #[cfg(test)]
    fn ordinary_leaves(&self) -> &[usize] {
        match &self.operands {
            ChainOperands::Owned(leaves) => leaves,
            ChainOperands::Ordinal { .. } => panic!("ordinary-chain test fixture"),
        }
    }
}

/// A one-based chain link. Both construction maps point into allocated chain
/// vectors, whose positions cannot reach `usize::MAX`; checked encoding retains
/// that invariant without imposing a smaller theory-size admission limit.
fn encoded_chain(position: usize) -> NonZeroUsize {
    NonZeroUsize::new(position.checked_add(1).expect("allocated chain position"))
        .expect("positive chain link")
}

/// Recover the zero-based position used by chain operands and counters.
fn chain_position(link: NonZeroUsize) -> usize {
    link.get() - 1
}

/// A conjunction or disjunction and its ordered operand occurrences.
fn connective_operands(node: NodeView<'_>) -> Option<(bool, &[usize])> {
    match node {
        NodeView::Or(operands) => Some((true, operands)),
        NodeView::And(operands) => Some((false, operands)),
        NodeView::Atom(_)
        | NodeView::False
        | NodeView::Implies(_, _)
        | NodeView::Threshold(_)
        | NodeView::ExtremumCut(_) => None,
    }
}

/// Classify interiors by distinct parents, retaining asserted roots. Markers
/// coalesce repeated child occurrences in one parent without a quadratic scan.
fn absorbed_nodes(theory: &Theory) -> Vec<bool> {
    let nodes = theory.view();
    let mut roots = vec![false; nodes.len()];
    for &root in theory.roots() {
        roots[root] = true;
    }
    let mut parent_count = vec![0usize; nodes.len()];
    let mut last_parent = vec![None; nodes.len()];
    for index in 0..nodes.len() {
        let pair;
        let operands = match nodes.node(index).expect("admitted node") {
            NodeView::Atom(_) | NodeView::False => continue,
            NodeView::And(operands) | NodeView::Or(operands) => operands,
            NodeView::Threshold(row) => row.conditions,
            NodeView::ExtremumCut(cut) => {
                if cut.endpoint_truth().is_none() {
                    for (&child, &rank) in cut.row.conditions.iter().zip(cut.row.ranks) {
                        if cut.qualifies(rank) && last_parent[child] != Some(index) {
                            last_parent[child] = Some(index);
                            parent_count[child] += 1;
                        }
                    }
                }
                continue;
            }
            NodeView::Implies(a, b) => {
                pair = [a, b];
                &pair
            }
        };
        for &child in operands {
            if last_parent[child] != Some(index) {
                last_parent[child] = Some(index);
                parent_count[child] += 1;
            }
        }
    }
    let mut absorbed = vec![false; nodes.len()];
    for index in 0..nodes.len() {
        let Some((disjunction, operands)) =
            connective_operands(nodes.node(index).expect("admitted node"))
        else {
            continue;
        };
        for &operand in operands {
            absorbed[operand] = !roots[operand]
                && parent_count[operand] == 1
                && connective_operands(nodes.node(operand).expect("admitted operand"))
                    .is_some_and(|(inner, _)| inner == disjunction);
        }
    }
    absorbed
}

/// Collect each live chain's distinct leaves once, in left-to-right order.
/// Interiors have one parent, so the live chains partition them; no completed
/// prefix is copied into its parent. A node-indexed chain marker coalesces
/// repeated leaves without searching the already collected operand vector.
///
/// The admitted DAG's edges point backwards. Each pending interior is therefore
/// replaced by smaller indices, and each interior belongs to just one walk.
/// With N nodes, E edges and R asserted-root occurrences, classification and
/// collection take O(N + E + R) work, O(N + E) temporary and retained
/// storage. The explicit stack has at most E + 1 entries and is reused
/// between chains; no recursive call uses the formula depth. Construction
/// remains infallible, as before.
fn chains(theory: &Theory) -> (Vec<Chain>, Vec<Option<NonZeroUsize>>, Vec<bool>) {
    let nodes = theory.view();
    let absorbed = absorbed_nodes(theory);
    let mut chains = Vec::new();
    let mut chain_of = vec![None; nodes.len()];
    let mut seen = vec![None; nodes.len()];
    let mut pending = Vec::new();
    for root in 0..nodes.len() {
        let Some((disjunction, _)) = connective_operands(nodes.node(root).expect("admitted node"))
        else {
            continue;
        };
        if absorbed[root] {
            continue;
        }
        let link = encoded_chain(chains.len());
        chain_of[root] = Some(link);
        let mut operands = Vec::new();
        pending.push(root);
        while let Some(operand) = pending.pop() {
            if seen[operand] == Some(link) {
                continue;
            }
            seen[operand] = Some(link);
            if operand == root || absorbed[operand] {
                let (_, children) =
                    connective_operands(nodes.node(operand).expect("admitted node"))
                        .expect("chain interior connective");
                // Reverse pushing preserves the first left-to-right occurrence.
                pending.extend(children.iter().rev().copied());
            } else {
                operands.push(operand);
            }
        }
        chains.push(Chain {
            disjunction,
            root,
            operands: ChainOperands::Owned(operands),
        });
    }
    (chains, chain_of, absorbed)
}

/// What a narrowing knows about a region, carried from a region to its
/// children: the knowledge of a region holds in every region inside it
/// (`FormulaBounds.known_mono`), so a child's narrowing starts from its
/// parent's knowledge and learns only what the split decided. A fresh
/// value knows nothing and is seeded in full on first use.
///
/// A value is linear in the theory: a bit pair over the nodes and one over
/// the atoms, a counter and witness bit per chain, a count per atom and processed state per
/// shared threshold row; the worklists of
/// a narrowing belong to the walker's [`NarrowingScratch`]. Its counters
/// have one width, chosen when the root value is made.
/// A split that offers one child to another worker clones it, so the
/// clone is the split's cost. A knowledge belongs to the narrower that
/// made it and to the region it was closed for: narrowing a region with a
/// knowledge from another narrower, theory, producer set or frozen mask,
/// or from a region not enclosing it, is unsound, and nothing checks it.
/// The proposers keep the invariant by carrying each region's knowledge
/// from its parent and by narrowing with the narrower that made it.
/// A completed possible-foundedness pass is inherited with the knowledge;
/// any newly false projected producer-body node invalidates it. An atom with
/// no positive occurrence in that projection can only remove itself from the
/// upper closure. An absent or foreign projection invalidates on every false
/// atom or node. Unchanged relaxation inputs need no repeat pass; worker scratch can
/// identify an irrelevant node but never establish completion itself.
///
/// Support rechecks inherit two monotone producer-row positions per atom,
/// allocated only after a head with more than two producers is reached. Their
/// compact width is bounded by the complete producer count. Failed prefixes
/// stay unavailable in descendants, while surviving endpoints are revalidated;
/// this never replaces complete coverage for zero or sole support. Initial
/// allocation is fallible and charged by the narrowing; cloning includes its
/// owned capacity under the existing infallible clone boundary.
///
/// Cloning owns an independent copy. [`Clone::clone_from`] overwrites every
/// field, reusing equal-length storage at the same counter width. The six
/// masks occupy disjoint slices of one owned block; copying also replaces its
/// node/atom boundaries, even when the total block length is unchanged. The
/// destination's previous knowledge contributes no authority; the source's
/// narrowing preconditions still apply. Changed lengths or widths use fresh
/// storage, with the same infallible allocation boundary as [`Clone::clone`].
#[derive(Debug)]
pub struct Knowledge<C: Class = AnswerSetsSought> {
    width: Width,
    class: PhantomData<C>,
}

impl<C: Class> Clone for Knowledge<C> {
    fn clone(&self) -> Self {
        Self {
            width: self.width.clone(),
            class: PhantomData,
        }
    }

    fn clone_from(&mut self, source: &Self) {
        match (&mut self.width, &source.width) {
            (Width::Compact16(destination), Width::Compact16(source)) => {
                destination.clone_from(source);
            }
            (Width::Compact32(destination), Width::Compact32(source)) => {
                destination.clone_from(source);
            }
            (Width::Native(destination), Width::Native(source)) => destination.clone_from(source),
            (destination, source) => destination.clone_from(source),
        }
    }
}

/// The knowledge at the counter width chosen when it was created: the
/// closure runs on one concrete width, chosen once.
#[derive(Clone, Debug)]
enum Width {
    Compact16(Known<u16>),
    Compact32(Known<u32>),
    Native(Known<usize>),
}

impl<C: Class> Knowledge<C> {
    /// Select the open atom to split on. An open atom marked in `choices`, the
    /// heads of the theory's atomic choice roots, ranks before every unmarked
    /// one: deciding the choices first leaves the atoms they derive to
    /// propagation and support. Among equally ranked atoms, the one whose
    /// chains the region has shortened the most wins; among those, the one
    /// with most unknown parents in this knowledge; ties, including all-zero
    /// scores, select the lowest atom. Empty `choices` rank by shortened
    /// chains and unknown parents alone.
    ///
    /// A chain is a conjunction or disjunction read as one node over its
    /// operands. Its members in a region are its open operands, and its own
    /// truth while that is unknown. The region has shortened it when its
    /// decisions settled an operand without settling the chain and two or
    /// more members remain. An atom's score adds, for each occurrence of the
    /// atom in such a chain, the chain's weight now less its weight with every
    /// operand open: a quarter for each member. The atom is found as an
    /// operand of the chain, or under at most two implications whose truth is
    /// unknown.
    ///
    /// `narrower` must be the index this knowledge was closed with, and the
    /// region, knowledge and choices must use the same atom universe and atom
    /// identities; their correspondence is a caller precondition, not checked
    /// here. This preference only orders an exhaustive split; it establishes
    /// no truth and does not complete propagation.
    ///
    /// For `A` atoms and `E` eligible open atoms the scan takes `O(A / 64 + E)`
    /// time and constant additional space, and, once the region has shortened
    /// a chain, the parents of each eligible atom besides. Eligible atoms are
    /// the open choice heads when any remain, otherwise all open atoms. It
    /// charges one count read per eligible atom and one unit per parent read;
    /// packed mask traversal is not separately charged.
    /// It polls cancellation before reading and reserves/refunds the same batched
    /// permits as [`Narrower::narrow_known_reserved`]. Call after composed
    /// propagation has reached its joint fixed point, so the selected
    /// subject ranks the final region once.
    ///
    /// # Errors
    /// The receipt's result retains a cancellation/deadline stop or the
    /// quota's refusal; a zero grant is [`Stop::WorkLimit`]. Every failed
    /// attempt retains its charged prefix and changes neither argument.
    ///
    /// # Panics
    /// Panics if it reads an open atom outside this knowledge's universe, or
    /// a node or chain outside it through an index of another theory,
    /// violating the caller's shape precondition.
    pub fn preferred_atom_reserved<Q: Quota + ?Sized>(
        &self,
        narrower: &Narrower,
        region: &Region,
        choices: &ChoiceHeads,
        cancellation: &Cancellation,
        work: &mut Meter<'_, Q>,
    ) -> PreferenceAttempt<Failure<Q::Error>> {
        let before = work.charged();
        let result = cancellation
            .poll()
            .map_err(Failure::from)
            .and_then(|()| self.preferred_atom(narrower, region, choices, work));
        work.refund();
        PreferenceAttempt {
            result,
            work: work.charged() - before,
        }
    }

    fn preferred_atom<Q: Quota + ?Sized>(
        &self,
        narrower: &Narrower,
        region: &Region,
        choices: &ChoiceHeads,
        work: &mut Meter<'_, Q>,
    ) -> Result<Option<usize>, Failure<Q::Error>> {
        match &self.width {
            Width::Compact16(known) => preferred_split(narrower, region, known, choices, work),
            Width::Compact32(known) => preferred_split(narrower, region, known, choices, work),
            Width::Native(known) => preferred_split(narrower, region, known, choices, work),
        }
    }

    /// Header, owned flag, seen and counter arrays in bytes. The shared
    /// theory, narrower and producer index are excluded, as are the walker's
    /// scratch, allocator bookkeeping and temporary clones.
    #[must_use]
    pub fn retained_bytes(&self) -> u128 {
        size_of::<Self>() as u128
            + match &self.width {
                Width::Compact16(known) => known.retained_bytes(),
                Width::Compact32(known) => known.retained_bytes(),
                Width::Native(known) => known.retained_bytes(),
            }
    }
}

impl<C: Count> Known<C> {
    /// Payload and capacities owned by this closure state; the enclosing
    /// [`Knowledge`] header is counted by its owner.
    fn retained_bytes(&self) -> u128 {
        self.masks.words.len() as u128 * size_of::<u64>() as u128
            + self.thresholds.len() as u128 * size_of::<thresholds::State>() as u128
            + self.support_progress.allocated_bytes()
            + [&self.neutral_operands, &self.unknown]
                .into_iter()
                .map(Counters::allocated_bytes)
                .sum::<u128>()
    }
}

#[cfg(test)]
mod tests;

/// What the index reads of a node: the atom it carries, or an implication's
/// operands. The nodes are decoded once into these, so the adjacencies built
/// from them read a slot on each of their passes instead of decoding again.
#[derive(Clone, Copy)]
enum NodeRead {
    Atom(usize),
    Implies(usize, usize),
    Other,
}

/// Every node's read, in node order.
fn node_reads(nodes: FormulaView<'_>) -> Result<Vec<NodeRead>, Stop> {
    let mut reads = Vec::new();
    reads
        .try_reserve_exact(nodes.len())
        .map_err(|_| Stop::Allocation)?;
    for index in 0..nodes.len() {
        reads.push(match nodes.node(index).map_err(|_| Stop::InvalidProgram)? {
            NodeView::Atom(atom) => NodeRead::Atom(atom),
            NodeView::Implies(a, b) => NodeRead::Implies(a, b),
            _ => NodeRead::Other,
        });
    }
    Ok(reads)
}

/// The ordered operand-to-parent incidences already chosen by chain formation.
/// Chains precede implications as in the original index; a repeated implication
/// operand is one incidence. Distinct atom nodes carrying the same atom remain
/// distinct occurrences when this stream is projected to atom operands.
fn dependencies<'a>(
    reads: &'a [NodeRead],
    chains: &'a [Chain],
) -> impl Iterator<Item = (usize, usize)> + Clone + 'a {
    chains
        .iter()
        .filter_map(|chain| match &chain.operands {
            ChainOperands::Owned(operands) => Some((chain, operands)),
            ChainOperands::Ordinal { .. } => None,
        })
        .flat_map(|(chain, operands)| operands.iter().map(move |&operand| (operand, chain.root)))
        .chain(reads.iter().enumerate().flat_map(|(index, read)| {
            let operands = match *read {
                NodeRead::Implies(a, b) => [Some(a), (b != a).then_some(b)],
                _ => [None, None],
            };
            operands
                .into_iter()
                .flatten()
                .map(move |operand| (operand, index))
        }))
}

/// Bound each stored count, not the total size of the theory. A chain learns
/// each collected operand once. An atom's initial unknown count includes every
/// parent occurrence of every node carrying it; thereafter it only decreases.
/// Distinct nodes with the same atom therefore contribute separately, even
/// when they share a parent. The sum is bounded by the allocated parent table.
/// This visits chain lengths and atom-node rows once during index construction.
fn counter_bound(
    chains: &[Chain],
    parents: &Adjacency,
    atom_nodes: &Adjacency,
    thresholds: &thresholds::Thresholds,
    extrema: &extrema::Extrema,
) -> usize {
    let chain_bound = chains
        .iter()
        .map(|chain| chain.leaves(extrema).len())
        .max()
        .unwrap_or(0);
    atom_nodes.iter().fold(chain_bound, |bound, nodes| {
        let occurrences = nodes.iter().fold(0usize, |count, &node| {
            count
                .checked_add(parents[node].len())
                .and_then(|count| count.checked_add(thresholds.parent_count(node)))
                .and_then(|count| count.checked_add(extrema.parent_count(node)))
                .expect("atom parent occurrences fit their allocated table")
        });
        bound.max(occurrences)
    })
}

/// Existing one-theory operations choose immediately; composed closure
/// defers preference until every subject has stopped deciding atoms.
#[derive(Clone, Copy)]
enum SplitSelection {
    Choose,
    Defer,
}

impl Narrower {
    /// Index the theory's DAG for narrowing. Use [`Self::try_new`] to receive
    /// compact-adjacency capacity and allocation refusals as [`Stop`].
    ///
    /// # Panics
    /// Panics if compact adjacency cannot be represented or reserved. Other
    /// index construction retains its existing infallible allocation behavior.
    #[must_use]
    pub fn new(theory: &Theory) -> Self {
        Self::try_new(theory).expect("region adjacency storage could not be reserved")
    }

    /// Index the same DAG using checked compact adjacency construction.
    /// Each incidence map reads its immutable edge stream twice and uses linear
    /// row scans, preserving row order and duplicates. Chain construction walks
    /// each final chain once with linear scratch; it never copies intermediate
    /// chain prefixes. The logical index receipt is one visit per native node and operand
    /// occurrence; construction passes and
    /// storage initialization are not additional charged propagation reads.
    /// Native rows also have an exact-prefix forest: sorting borrowed row IDs
    /// takes O(R log R * K) term comparisons in the worst case for R rows of at most
    /// K grouped terms; prefix discovery and checked incidence construction take
    /// O(E + R), where E is the number of grouped terms. This derived index keeps
    /// at most R - 1 links and does not change the logical index receipt.
    /// When unit rows exist, immutable anchor projections retain one entry per
    /// eligible row and matching Boolean chain, with sparse reverse chain
    /// lookup. Chain minima are read once; their operand order is unchanged.
    /// For N nodes, U unit rows, C chains, L chain leaves and A anchors, this
    /// adds O(N + R + U log U + L + (R + C + L) log(A + 1)) preparation work,
    /// including the per-chain anchored-cone summary, and O(U + C) storage,
    /// with fallible reservations. This anchor projection has no row/chain
    /// pairs or node-sized offsets. With no unit row it performs no allocation
    /// or chain scan. Runtime anchor lookups, posting visits and exact-prefix
    /// comparisons consume propagation work; no per-Boolean mutable state is added.
    ///
    /// A separate capacity projection retains conjunction/row intersections
    /// containing at least two distinct necessary unit contributions. It joins
    /// direct conjunction leaves and necessary aliases from original root
    /// implications with the existing row incidences. Its preparation work is
    /// O(R + C + D + B log(B + 1) + L log(B + 1) + J + sum(Pc log(Pc + 1))),
    /// where D counts root discovery visits (including repeated double-negation
    /// and target-incidence scans), B the collected aliases, J the projection's
    /// incidence visits, and Pc its entries before deduplication for chain c.
    /// Retained storage is O(R + I + T) for row offsets, I retained intersections
    /// and T distinct required conditions; a dense incidence join can produce
    /// a dense projection. Temporary alias and per-chain projection vectors can
    /// exceed the deduplicated payload. Reservations are fallible. There is no
    /// per-region capacity cache; its runtime visits consume propagation work.
    /// Original-root aliases are never used in frozen-reduct propagation.
    /// This constructor has no memory allowance. Callers can budget retained
    /// capacity publication using [`Self::capacity_index_bytes`]; temporary
    /// preparation peaks can precede that publication check.
    ///
    /// # Errors
    /// Returns [`Stop::Allocation`] for compact-adjacency offset overflow or
    /// reservation failure. Chain construction and later knowledge allocation
    /// retain their existing infallible behavior; this is not universal OOM
    /// recovery. An invalid operand view returns [`Stop::InvalidProgram`].
    /// This constructor has no independent cancellation contract.
    pub fn try_new(theory: &Theory) -> Result<Self, Stop> {
        let nodes = theory.view();
        let (mut chains, mut chain_of, absorbed) = chains(theory);
        let extrema = extrema::Extrema::prepare(theory)?;
        extrema.append_chains(&mut chains, &mut chain_of)?;
        let witness_chains = witnesses::nested(&chains, &chain_of, &extrema)?;
        let thresholds = thresholds::Thresholds::prepare(
            theory,
            &chains,
            &chain_of,
            &extrema,
            !witness_chains.is_empty(),
        )?;
        let reads = node_reads(nodes)?;
        let parents = Adjacency::build(nodes.len(), dependencies(&reads, &chains))?;
        let atom_operands = Adjacency::try_build(
            nodes.len(),
            dependencies(&reads, &chains)
                .chain(thresholds.dependencies())
                .filter_map(|(operand, parent)| match reads.get(operand) {
                    Some(NodeRead::Atom(atom)) => Some(Ok((parent, *atom))),
                    Some(_) => None,
                    None => Some(Err(Stop::InvalidProgram)),
                }),
        )?;
        let atom_nodes = Adjacency::build(
            theory.atom_count(),
            reads
                .iter()
                .enumerate()
                .filter_map(|(index, read)| match *read {
                    NodeRead::Atom(atom) => Some((atom, index)),
                    _ => None,
                }),
        )?;
        let counter_bound = counter_bound(&chains, &parents, &atom_nodes, &thresholds, &extrema);
        let mut result = Self {
            parents,
            atom_nodes,
            chains,
            chain_of,
            absorbed,
            atom_operands,
            counter_bound,
            thresholds,
            extrema,
            equal_extrema: extrema::EqualWitnesses::default(),
            witness_chains,
            work: u64::try_from(nodes.len() as u128 + theory.parts().occurrences() as u128)
                .map_err(|_| Stop::Allocation)?,
        };
        result.equal_extrema = extrema::EqualWitnesses::prepare(&result)?;
        Ok(result)
    }

    /// Additional retained native-extrema index capacity. Dedicated owners use
    /// their actual headers and vector capacities. For shared containers, native
    /// Chain slots plus unused capacity and the whole witness-role and anchor
    /// projection payloads are
    /// conservatively attributed to native cuts; live ordinary Chain slots are
    /// excluded. Zero-cut theories report zero. Temporary preparation and
    /// per-chain counters already in knowledge accounting are excluded.
    #[must_use]
    pub fn extremum_index_bytes(&self) -> u128 {
        if self.extrema.is_empty() {
            return 0;
        }
        let native_chains = self.extrema.chain_count();
        let shared = if native_chains == 0 {
            0
        } else {
            (native_chains as u128 + (self.chains.capacity() - self.chains.len()) as u128)
                * size_of::<Chain>() as u128
                + self.witness_chains.capacity() as u128 * size_of::<u8>() as u128
                + self.thresholds.connective_storage_bytes()
        };
        size_of::<extrema::Extrema>() as u128
            + size_of::<extrema::EqualWitnesses>() as u128
            + self.extrema.retained_bytes()
            + self.equal_extrema.retained_bytes()
            + shared
    }

    /// Additional retained cardinality-capacity projection storage. The shared
    /// immutable projection owns its actual vector capacities; no capacity
    /// state is cloned with regions. Temporary preparation storage is excluded.
    #[must_use]
    pub fn capacity_index_bytes(&self) -> u128 {
        self.thresholds.capacity_storage_bytes()
    }

    /// Direct Boolean parents followed by ordinal-cut parents. The ordinal
    /// incidences are streamed from compact row postings, never materialized.
    // Hot in the narrowing's closure; the hint measured to pay.
    #[inline]
    fn logical_parents(&self, node: usize) -> impl DoubleEndedIterator<Item = usize> + Clone + '_ {
        self.parents[node]
            .iter()
            .copied()
            .chain(self.extrema.parents(node))
    }

    /// The logical index receipt: one visit per node and operand occurrence.
    /// Construction passes, including native-row sorting and prefix discovery,
    /// are preparation costs rather than additional propagation reads.
    #[must_use]
    pub fn work(&self) -> u64 {
        self.work
    }

    /// Knowledge of nothing, for the root of a tree over this theory.
    #[must_use]
    pub fn knowledge(&self) -> Knowledge<AnswerSetsSought> {
        self.class_knowledge()
    }

    /// Fresh closure knowledge for one frozen reduct query. It cannot be
    /// passed to original-candidate narrowing. Theory and mask identity remain
    /// the same caller preconditions as frozen narrowing.
    #[must_use]
    pub fn frozen_knowledge(&self) -> Knowledge<Countermodels> {
        self.class_knowledge()
    }

    fn class_knowledge<C: Class>(&self) -> Knowledge<C> {
        Knowledge {
            class: PhantomData,
            width: if compact_fits::<u16>(self.counter_bound) {
                Width::Compact16(self.root_known())
            } else if compact_fits::<u32>(self.counter_bound) {
                Width::Compact32(self.root_known())
            } else {
                Width::Native(self.root_known())
            },
        }
    }

    /// The root's closure state at one counter width.
    fn root_known<C: Count>(&self) -> Known<C> {
        let mut unknown = Counters::zeros(self.atom_nodes.len());
        for (atom, nodes) in self.atom_nodes.iter().enumerate() {
            for &node in nodes {
                unknown.add(
                    atom,
                    self.parents[node].len()
                        + self.thresholds.parent_count(node)
                        + self.extrema.parent_count(node),
                );
            }
        }
        let mut known = Known::empty(self.parents.len(), self.chains.len(), unknown);
        known.thresholds = self.thresholds.knowledge();
        known
    }

    /// Narrow the region to the fixed point of the closure's rules from
    /// what is already known about it, [`Self::knowledge`] for the root and
    /// the parent's knowledge for a child, learning only the decisions the
    /// knowledge has not seen, and leave the knowledge closed for the
    /// region's children.
    ///
    /// `knowledge` is this narrower's, closed for a region enclosing this
    /// one under the same `producers` and `frozen` mask, as [`Knowledge`]
    /// states; the narrowing cannot tell a foreign knowledge from its own.
    ///
    /// The attempt reports the stop when narrowing exceeds its work or
    /// propagation ceiling, or control stops it. The region then holds the decisions the
    /// closure had learned before the stop, and the knowledge is partly
    /// closed: both sound, neither to be reused; the proposers abandon the
    /// region.
    ///
    /// Frozen knowledge cannot enter this candidate operation.
    ///
    /// ```compile_fail
    /// use zetesis_algebra::Cancellation;
    /// use zetesis_ferraris::{Narrower, NarrowingScratch, OriginalSubject, Region, RegionLimits};
    /// fn wrong_class(index: &Narrower, subject: OriginalSubject<'_>, region: &mut Region) {
    ///     let mut knowledge = index.frozen_knowledge();
    ///     index.narrow_known(subject, region, &mut knowledge, &mut NarrowingScratch::default(),
    ///         RegionLimits::default(), &Cancellation::default());
    /// }
    /// ```
    pub fn narrow_known(
        &self,
        subject: OriginalSubject<'_>,
        region: &mut Region,
        knowledge: &mut Knowledge,
        scratch: &mut NarrowingScratch,
        limits: RegionLimits,
        cancellation: &Cancellation,
    ) -> NarrowingAttempt {
        let subject = Context::from(subject);
        let attempt = self.narrow_with(
            (subject, SplitSelection::Choose),
            region,
            knowledge,
            scratch,
            &mut Meter::local(limits.max_work),
            cancellation,
        );
        NarrowingAttempt {
            result: attempt.result.map_err(Failure::into_stop),
            statistics: attempt.statistics,
            preferred: attempt.preferred,
        }
    }

    /// Narrow a region of the theory's frozen reduct under a candidate from
    /// what is already known about it, as [`Self::narrow_known`] does for
    /// the candidate tree: a node false in the subject's truth, the
    /// candidate's truth of every node, reads as falsum (`FerrarisMask`), and
    /// the rest of the DAG is read unchanged. No support cut applies, since a model of the
    /// reduct need not be supported: this narrows the proper-subset query,
    /// not the candidate tree. `knowledge` is this narrower's, closed for an
    /// enclosing region of the same query under the same truth, with the
    /// precondition [`Knowledge`] states.
    ///
    /// Failures and receipts follow [`Self::narrow_known`].
    ///
    /// Candidate knowledge cannot enter a reduct query. Fresh frozen knowledge
    /// comes from [`Self::frozen_knowledge`], not a relabelled candidate state.
    ///
    /// ```compile_fail
    /// use zetesis_algebra::Cancellation;
    /// use zetesis_ferraris::{FrozenSubject, Narrower, NarrowingScratch, Region, RegionLimits};
    /// fn wrong_class(index: &Narrower, subject: FrozenSubject<'_>, region: &mut Region) {
    ///     let mut knowledge = index.knowledge();
    ///     index.narrow_frozen_known(subject, region, &mut knowledge, &mut NarrowingScratch::default(),
    ///         RegionLimits::default(), &Cancellation::default());
    /// }
    /// ```
    pub fn narrow_frozen_known(
        &self,
        subject: FrozenSubject<'_>,
        region: &mut Region,
        knowledge: &mut Knowledge<Countermodels>,
        scratch: &mut NarrowingScratch,
        limits: RegionLimits,
        cancellation: &Cancellation,
    ) -> NarrowingAttempt {
        let subject = Context::from(subject);
        let attempt = self.narrow_with(
            (subject, SplitSelection::Choose),
            region,
            knowledge,
            scratch,
            &mut Meter::local(limits.max_work),
            cancellation,
        );
        NarrowingAttempt {
            result: attempt.result.map_err(Failure::into_stop),
            statistics: attempt.statistics,
            preferred: attempt.preferred,
        }
    }

    /// Narrow original candidates with work granted in batches by `quota`
    /// (see [`Quota`]): the same closure and decisions as
    /// [`Self::narrow_known`], with every charged node, parent, producer or
    /// open-atom read spending one permit, so a refused grant prevents that
    /// read and the receipt counts the permits spent. The quota is consulted
    /// at most once every [`NARROWING_BATCH`] charged reads, so its control
    /// polls are at most that many reads apart; a quota that grants what
    /// remains refuses a work limit at the same read as per-read charging.
    /// Unspent permits are refunded on every outcome. This operation polls
    /// `cancellation` before any mutation.
    /// The preconditions of [`Self::narrow_known`] apply, and a failed
    /// attempt's region and knowledge must be abandoned.
    pub fn narrow_known_reserved<Q: Quota + ?Sized>(
        &self,
        subject: OriginalSubject<'_>,
        region: &mut Region,
        knowledge: &mut Knowledge,
        scratch: &mut NarrowingScratch,
        cancellation: &Cancellation,
        work: &mut Meter<'_, Q>,
    ) -> NarrowingAttempt<Failure<Q::Error>> {
        let subject = Context::from(subject);
        self.narrow_with(
            (subject, SplitSelection::Choose),
            region,
            knowledge,
            scratch,
            work,
            cancellation,
        )
    }

    /// Close original-candidate knowledge without selecting a split atom.
    /// This has the propagation, ownership and failure contracts of
    /// [`Self::narrow_known_reserved`], but charges no preference scan and
    /// returns no preference. Compose several such
    /// closures to a joint fixed point, then select once with
    /// [`Knowledge::preferred_atom_reserved`].
    pub fn propagate_known_reserved<Q: Quota + ?Sized>(
        &self,
        subject: OriginalSubject<'_>,
        region: &mut Region,
        knowledge: &mut Knowledge,
        scratch: &mut NarrowingScratch,
        cancellation: &Cancellation,
        work: &mut Meter<'_, Q>,
    ) -> NarrowingAttempt<Failure<Q::Error>> {
        self.narrow_with(
            (Context::from(subject), SplitSelection::Defer),
            region,
            knowledge,
            scratch,
            work,
            cancellation,
        )
    }

    /// Narrow a frozen reduct with work granted in batches by `quota`, as
    /// [`Self::narrow_known_reserved`] does for original candidates. The
    /// preconditions of [`Self::narrow_frozen_known`] apply.
    pub fn narrow_frozen_known_reserved<Q: Quota + ?Sized>(
        &self,
        subject: FrozenSubject<'_>,
        region: &mut Region,
        knowledge: &mut Knowledge<Countermodels>,
        scratch: &mut NarrowingScratch,
        cancellation: &Cancellation,
        work: &mut Meter<'_, Q>,
    ) -> NarrowingAttempt<Failure<Q::Error>> {
        let subject = Context::from(subject);
        self.narrow_with(
            (subject, SplitSelection::Choose),
            region,
            knowledge,
            scratch,
            work,
            cancellation,
        )
    }

    /// Propagate one frozen probe without ranking an unused split. This uses
    /// the same closure, polling and typed failures as frozen narrowing; only
    /// the final open-atom preference scan is omitted. The caller retains the
    /// frozen-knowledge ownership preconditions of `narrow_frozen_known`.
    pub(crate) fn propagate_frozen_known_reserved<Q: Quota + ?Sized>(
        &self,
        subject: FrozenSubject<'_>,
        region: &mut Region,
        knowledge: &mut Knowledge<Countermodels>,
        scratch: &mut NarrowingScratch,
        cancellation: &Cancellation,
        work: &mut Meter<'_, Q>,
    ) -> NarrowingAttempt<Failure<Q::Error>> {
        self.narrow_with(
            (Context::from(subject), SplitSelection::Defer),
            region,
            knowledge,
            scratch,
            work,
            cancellation,
        )
    }

    fn narrow_with<C: ReadingClass, Q: Quota + ?Sized>(
        &self,
        (subject, selection): (Context<'_, C>, SplitSelection),
        region: &mut Region,
        knowledge: &mut Knowledge<C>,
        scratch: &mut NarrowingScratch,
        work: &mut Meter<'_, Q>,
        cancellation: &Cancellation,
    ) -> NarrowingAttempt<Failure<Q::Error>> {
        let before = work.charged();
        let mut statistics = NarrowingStatistics::default();
        let mut preferred = None;
        let result = cancellation.poll().map_err(Failure::from).and_then(|()| {
            // Select the counter width once for the closure.
            let narrowing = match &mut knowledge.width {
                Width::Compact16(known) => {
                    self.narrow_known_width(subject, region, known, scratch, work, &mut statistics)
                }
                Width::Compact32(known) => {
                    self.narrow_known_width(subject, region, known, scratch, work, &mut statistics)
                }
                Width::Native(known) => {
                    self.narrow_known_width(subject, region, known, scratch, work, &mut statistics)
                }
            }?;
            if matches!(narrowing, Narrowing::Fixed { .. })
                && matches!(selection, SplitSelection::Choose)
            {
                preferred = match subject.generator_order() {
                    Some(order) => {
                        order.preferred(self, subject.theory(), region, knowledge, work)?
                    }
                    None => knowledge.preferred_atom(self, region, subject.choices(), work)?,
                };
            }
            Ok(narrowing)
        });
        work.refund();
        statistics.work = work.charged() - before;
        statistics.support_explanations.peak_bytes = scratch.learning_peak_bytes();
        statistics.learning_occupancy = LearningOccupancy {
            theory_rows: scratch.learned_rows() as u64,
            bound_rows: scratch.bound_rows() as u64,
            evicted: scratch.learned_evictions() + scratch.bound_evictions(),
            peak_bytes: scratch.learning_peak_bytes(),
        };
        NarrowingAttempt {
            result,
            statistics,
            preferred,
        }
    }

    /// The closure and the region's new decisions, at the knowledge's
    /// counter width. Split selection is a separate read of the closed state.
    fn narrow_known_width<W: Count, C: ReadingClass, Q: Quota + ?Sized>(
        &self,
        subject: Context<'_, C>,
        region: &mut Region,
        known: &mut Known<W>,
        scratch: &mut NarrowingScratch,
        work: &mut Meter<'_, Q>,
        statistics: &mut NarrowingStatistics,
    ) -> Result<Narrowing, Failure<Q::Error>> {
        // Whatever an earlier narrowing that refuted or stopped left here
        // belongs to another region; it is discarded before this one reads.
        scratch.common.prepare(subject.theory().atom_count());
        scratch.common.founded.end_local();
        if subject.producers().is_some() && subject.frozen().is_none() {
            // Only original support consumes this preparation. Candidate bounds
            // and frozen queries may share scratch without replacing its owner.
            scratch.common.founded.forget_foreign(subject.theory());
            scratch
                .common
                .founded
                .begin_local(subject.theory(), known.founded_closed, work)?;
        }
        // Only the owner's carrier matches and captures rows. Restriction
        // and frozen visits suspend the ledger without clearing it. A bound
        // visit swaps in the bound-class ledger first, then prepares it.
        scratch.common.matching = subject.learning().is_some();
        if let Some(owner) = subject.learning() {
            scratch.learning.current().prepare(owner);
            scratch.learning.current().begin_narrowing();
            scratch.common.match_dirty = true;
            scratch.learning.decided.clear();
        }
        let mut closure = NarrowingState {
            known: known.borrow(),
            lists: &mut scratch.common,
            learning: C::borrow_learning(&mut scratch.learning),
            hooks: reason_hooks::NoLog,
        };
        if closure.close(subject, self, region, work, statistics)? == Step::Contradiction {
            drop(closure);
            self.remember_refuted_conflict(subject, region, known, scratch, work, statistics)?;
            return Ok(Narrowing::Refuted);
        }
        // The atoms this closure learned decide the region; the region's own
        // decisions, the split's and those made here, are then all seen.
        let mut changed = false;
        for atom in closure.lists.learned.drain(..) {
            let was_open = region.is_open(atom);
            let decided = if closure.known.atom_sure.contains(atom) {
                statistics.held += u64::from(was_open);
                region.hold(atom)
            } else {
                statistics.cut += u64::from(was_open);
                region.cut(atom)
            };
            debug_assert!(decided, "a learned atom agrees with the region");
            changed |= was_open;
        }
        region.snapshot_decided(&mut closure.known.seen);
        Ok(Narrowing::Fixed { changed })
    }

    /// Record a conflict or bound row from a carrier region this closure
    /// just refuted, when no founded or already-matching row explained it.
    /// Restriction and frozen subjects never reach this: they are not
    /// carriers. A bound carrier records a bound-class row. Minimization
    /// probes set `skip_capture` and are ignored.
    fn remember_refuted_conflict<W: Count, C: ReadingClass, Q: Quota + ?Sized>(
        &self,
        subject: Context<'_, C>,
        region: &Region,
        known: &mut Known<W>,
        scratch: &mut NarrowingScratch,
        work: &mut Meter<'_, Q>,
        statistics: &mut NarrowingStatistics,
    ) -> Result<(), Failure<Q::Error>> {
        if !scratch.common.matching || scratch.learning.skip_capture {
            return Ok(());
        }
        if subject.learning().is_none() {
            return Ok(());
        }
        if statistics.support_explanations.certified != 0
            || statistics.support_explanations.refuted != 0
        {
            return Ok(());
        }
        let bound = subject.learning().is_some_and(LearningOwner::is_bound);
        if bound {
            if !scratch.learning.current().can_capture_bound() {
                return Ok(());
            }
        } else if !scratch.learning.current().can_capture_conflict() {
            return Ok(());
        }
        let core = subject
            .learning()
            .expect("carrier already checked")
            .limits()
            .conflict_core;
        if core == ConflictCore::Used {
            if !bound && scratch.common.classical_closure != ClassicalClosure::Closed {
                self.capture_used(subject.theory(), region, known, scratch, work, statistics)?;
            }
            return Ok(());
        }
        let minimized;
        let input = if core == ConflictCore::Minimized
            && let Some(original) = subject.original_subject()
        {
            let decided: Vec<(usize, bool)> = region.decided().collect();
            if decided.is_empty() {
                return Ok(());
            }
            minimized =
                self.minimize_conflict_core(original, decided, scratch, work, statistics)?;
            ledger::ConflictInput::Minimized(&minimized)
        } else {
            ledger::ConflictInput::Region(region)
        };
        let owner = subject.learning().expect("carrier already checked");
        if owner.is_bound() {
            if !scratch.learning.current().can_capture_bound() {
                return Ok(());
            }
            scratch.learning.current().capture_bound(
                input,
                work,
                &mut statistics.bound_explanations,
            )
        } else {
            scratch.learning.current().capture_conflict(
                input,
                work,
                &mut statistics.conflict_explanations,
            )
        }
    }

    /// Replay the original theory's classical closure with the same kernel.
    /// The caller has reset the discarded knowledge/scratch and controls the
    /// event lifetime. No producers, objective, learned rows or frozen mask
    /// enter this context; unsupported explanations never become axioms.
    fn close_used<W: Count, Q: Quota + ?Sized, H: reason_hooks::Hooks>(
        &self,
        theory: &Theory,
        region: &Region,
        closure: &mut NarrowingState<'_, W, AnswerSetsSought, H>,
        work: &mut Meter<'_, Q>,
        statistics: &mut NarrowingStatistics,
    ) -> Result<Step, H::Error<Q::Error>> {
        closure.lists.matching = false;
        closure.lists.match_dirty = false;
        closure.close(
            Context::from(OriginalSubject::new(theory, None)),
            self,
            region,
            work,
            statistics,
        )
    }

    /// Drop decided literals that a fresh carrier narrowing still refutes
    /// without. Each probe reuses this worker's scratch and ledger but does
    /// not capture. A literal that a probe does not refute is kept. The
    /// original set is returned if it is already a singleton.
    fn minimize_conflict_core<Q: Quota + ?Sized>(
        &self,
        subject: OriginalSubject<'_>,
        mut decided: Vec<(usize, bool)>,
        scratch: &mut NarrowingScratch,
        work: &mut Meter<'_, Q>,
        statistics: &mut NarrowingStatistics,
    ) -> Result<Vec<(usize, bool)>, Failure<Q::Error>> {
        let atoms = subject.theory().atom_count();
        let context = Context::from(subject);
        let before = decided.len();
        let mut index = 0;
        scratch.learning.skip_capture = true;
        let result = (|| {
            while index < decided.len() && decided.len() > 1 {
                work.poll().map_err(Failure::from)?;
                let mut trial_set = decided.clone();
                trial_set.remove(index);
                let mut trial = Region::all_open(atoms);
                for &(atom, value) in &trial_set {
                    if value {
                        if !trial.hold(atom) {
                            return Err(Failure::from(Stop::InvalidProgram));
                        }
                    } else if !trial.cut(atom) {
                        return Err(Failure::from(Stop::InvalidProgram));
                    }
                }
                let mut knowledge = self.knowledge();
                let refuted = match &mut knowledge.width {
                    Width::Compact16(known) => {
                        self.conflict_probe(context, &mut trial, known, scratch, work)?
                    }
                    Width::Compact32(known) => {
                        self.conflict_probe(context, &mut trial, known, scratch, work)?
                    }
                    Width::Native(known) => {
                        self.conflict_probe(context, &mut trial, known, scratch, work)?
                    }
                };
                if refuted {
                    decided.remove(index);
                } else {
                    index += 1;
                }
            }
            Ok(())
        })();
        scratch.learning.skip_capture = false;
        result?;
        let dropped = (before - decided.len()) as u64;
        if subject.learning.is_some_and(LearningOwner::is_bound) {
            statistics.bound_explanations.shrunk += dropped;
        } else {
            statistics.conflict_explanations.shrunk += dropped;
        }
        Ok(decided)
    }

    /// One minimization probe: close the trial region under a fresh knowledge
    /// without selecting a split and without capturing. Does not refund the
    /// caller's meter.
    fn conflict_probe<W: Count, C: ReadingClass, Q: Quota + ?Sized>(
        &self,
        subject: Context<'_, C>,
        region: &mut Region,
        known: &mut Known<W>,
        scratch: &mut NarrowingScratch,
        work: &mut Meter<'_, Q>,
    ) -> Result<bool, Failure<Q::Error>> {
        scratch.common.prepare(subject.theory().atom_count());
        scratch.common.founded.end_local();
        if subject.producers().is_some() && subject.frozen().is_none() {
            scratch.common.founded.forget_foreign(subject.theory());
            scratch
                .common
                .founded
                .begin_local(subject.theory(), known.founded_closed, work)?;
        }
        scratch.common.matching = subject.learning().is_some();
        if let Some(owner) = subject.learning() {
            scratch.learning.current().prepare(owner);
            scratch.learning.current().begin_narrowing();
            scratch.common.match_dirty = true;
            scratch.learning.decided.clear();
        }
        let mut closure = NarrowingState {
            known: known.borrow(),
            lists: &mut scratch.common,
            learning: C::borrow_learning(&mut scratch.learning),
            hooks: reason_hooks::NoLog,
        };
        let mut unused = NarrowingStatistics::default();
        Ok(closure.close(subject, self, region, work, &mut unused)? == Step::Contradiction)
    }
}

/// The open atom to split on. Atoms marked in `choices` rank before every
/// unmarked one. Among equally ranked atoms the region's own state decides
/// first: the atom whose chains the region has shortened the most
/// (`preference` states the score), where one more decision does the most.
/// Then the one with the most parents still unknown, whose decision the
/// theory is most sensitive to, as a clause search branches on the variable
/// with the most unresolved occurrences; ties go to the lower atom. The
/// counts are kept as parents become known, so ranking reads each eligible
/// atom once, and its parents once the region has shortened a chain. Packed
/// choice filtering omits atoms that cannot win without changing the ordering.
fn preferred_split<C: Count, Q: Quota + ?Sized>(
    narrower: &Narrower,
    region: &Region,
    known: &Known<C>,
    choices: &ChoiceHeads,
    work: &mut Meter<'_, Q>,
) -> Result<Option<usize>, Failure<Q::Error>> {
    let mut best: Option<(usize, (u64, usize))> = None;
    choices.try_for_each_eligible(region, |atom| -> Result<(), Failure<Q::Error>> {
        work.tick()?;
        let shortened = if known.shortened {
            narrower.shortened_weight_at(known, atom, work)?
        } else {
            0
        };
        let rank = (shortened, known.unknown.get(atom));
        if best.is_none_or(|(_, best)| rank > best) {
            best = Some((atom, rank));
        }
        Ok(())
    })?;
    Ok(best.map(|(atom, _)| atom))
}

/// What every candidate of the region must make of each node and each
/// atom: known to hold, known to fail, or open. One bit pair over the
/// nodes, one over the atoms, and processed evidence for each chain, closed under the
/// upward rules from a node's operands and the downward rules from a node's
/// own knowledge until nothing changes: unit propagation on the theory
/// itself, with a node shared by several parents known once for all of
/// them (`FormulaBounds.Known`, `known_sound`; the chain rules are
/// `FormulaChains`). The closure is driven by a worklist: a node that
/// learns something is revisited once, and only its parents, operands and
/// dependent producers are read, a chain learning from an operand by one
/// counter or witness step. Until a witness settles the chain, a disjunction
/// counts failing operands and records whether a holding operand was processed;
/// a conjunction dually counts holding operands and records a failing witness.
/// Pending events contribute neither, and settled counters need no further update.
#[derive(Debug)]
struct Known<C> {
    masks: Masks,
    /// Per chain, processed neutral operands: false for OR, true for AND.
    /// The count preserves distinct operand-node occurrences, including nodes
    /// that denote the same atom. Repeated identical leaves are coalesced by
    /// chain formation. It is exact until an absorbing witness is processed;
    /// later operand events leave the now-irrelevant count unchanged. A Used
    /// replay reads these cells through first-touch tags
    /// (`counters::Initialized`), never their abandoned values.
    neutral_operands: Counters<C>,
    /// Per atom, the parents of its nodes not yet known: the split ranking.
    /// A parent is counted once here and taken off once when it is
    /// revisited, so the count never goes below zero.
    unknown: Counters<C>,
    /// Processed sums, required bounds and monotone cursors per shared row.
    thresholds: Box<[thresholds::State]>,
    /// The roots, falsum and every atom's support have been seeded once;
    /// later closures learn only decisions not yet known.
    seeded: bool,
    /// A successful possible-foundedness pass covered every uncut atom, and
    /// no projected body input has become false since. This has the same original
    /// subject and enclosing-region preconditions as every inherited mask.
    founded_closed: bool,
    /// Completed unavailable producer prefixes, inherited only by descendants.
    support_progress: support::Progress,
    /// A closure settled an operand of a chain and left it two or more
    /// members (`preference`). Without this every atom's shortened weight is
    /// zero, so the split ranking reads none. The chain may since have been
    /// settled: with it the weights may all be zero as well.
    shortened: bool,
}

impl<C: Clone> Clone for Known<C> {
    fn clone(&self) -> Self {
        Self {
            masks: self.masks.clone(),
            neutral_operands: self.neutral_operands.clone(),
            unknown: self.unknown.clone(),
            thresholds: self.thresholds.clone(),
            seeded: self.seeded,
            founded_closed: self.founded_closed,
            support_progress: self.support_progress.clone(),
            shortened: self.shortened,
        }
    }

    fn clone_from(&mut self, source: &Self) {
        self.masks.clone_from(&source.masks);
        self.neutral_operands.clone_from(&source.neutral_operands);
        self.unknown.clone_from(&source.unknown);
        self.thresholds.clone_from(&source.thresholds);
        self.seeded = source.seeded;
        self.founded_closed = source.founded_closed;
        self.support_progress.clone_from(&source.support_progress);
        self.shortened = source.shortened;
    }
}

/// What seeding or delivering a tier did: its outcome and the reads it
/// charged.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct LearningAttempt<E = Stop> {
    /// A stop of the quota, a cancellation or an allocation refusal; an
    /// exhausted sharing allowance is not a stop.
    pub result: Result<(), E>,
    /// Reads charged to the quota.
    pub work: u64,
}

/// The worklists of a narrowing: what a closure has learned and must still
/// propagate. They belong to the walker, not to a region's knowledge: one
/// value serves every narrowing a walker makes, keeping the capacity its
/// worklists grew, and a knowledge copied at a split carries none. Its
/// contents mean nothing between narrowings; each narrowing empties it
/// first, so whatever a refuted, stopped or cancelled narrowing left is never
/// read by the next. Its capacity grows with the largest closure a walker
/// has made and is held until the value is dropped.
#[derive(Debug, Default)]
pub struct NarrowingScratch {
    common: CommonScratch,
    learning: LearningScratch,
    arithmetic: arithmetic::runtime::ArithmeticScratch,
    /// The walker's size-specialized narrowing state ([`small`]).
    small: Option<Box<small::SmallScratch>>,
}

/// Worklists shared by original and frozen closure execution.
#[derive(Debug, Default)]
struct CommonScratch {
    /// The atoms this closure decided, not yet told to the region.
    learned: Vec<usize>,
    /// Nodes that learned something, with what, and have not been revisited.
    nodes: Vec<(usize, bool)>,
    /// Atoms whose support must be rechecked; queued only when producers
    /// are known, since only they say what supports an atom.
    heads: Vec<usize>,
    /// One bit per atom, set exactly while the atom is in `heads`, so an
    /// atom's recheck is queued once until it runs.
    pending: Words<u64>,
    /// Original-subject rows awaiting prefix/Boolean requirement transport.
    threshold_rows: Vec<usize>,
    /// One bit per row, set exactly while it is in `threshold_rows`.
    pending_thresholds: Words<u64>,
    /// Original-subject arithmetic checks, deferred until mandatory propagation
    /// reaches a fixed point. These entries never change transport order.
    residual_rows: Vec<usize>,
    /// One bit per row, set exactly while it is in `residual_rows`.
    pending_residuals: Words<u64>,
    /// Reversed suffix gcds for one drained residual row; never inherited.
    residual_suffix: Vec<i128>,
    /// Optional reachable-sum scratch; rebuilt from each drained row snapshot.
    possible_sums: Words<u64>,
    /// Shared connective views and dirty worklists belong to the walker.
    witnesses: witnesses::Scratch,
    /// Possible founded atoms, computed only with complete original producers.
    founded: founded::Scratch,
    /// Per-call scheduling state, suspended by restriction and frozen entries.
    /// Neither flag supplies a learning capability: only candidate execution
    /// can borrow the worker's separate ledger and matching buffers.
    matching: bool,
    /// The active carrier's knowledge changed since its last matching step.
    match_dirty: bool,
    /// How far this narrowing is known to have closed under the classical
    /// rules. Keeping it costs ordinary narrowing one store per narrowing and
    /// one load, with at most one store, per learned-row or foundedness step
    /// and per declined possible-sum check; no visit.
    classical_closure: ClassicalClosure,
}

/// A narrowing's classical closure as far as it is known. `Short` and `Closed`
/// are final for the narrowing: each records the first of the two events.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ClassicalClosure {
    /// Neither a classical fixed point nor a declined check has occurred.
    #[default]
    Open,
    /// An optional possible-sum check declined first. Its row left the queue
    /// unchecked, so the knowledge may stop short of the classical fixed point
    /// even once every queue is empty.
    Short,
    /// The narrowing reached a classical fixed point without contradiction
    /// before a learned-row or possible-foundedness step ran: every classical
    /// queue was empty and no optional check had declined. Its knowledge was
    /// then closed under the classical rules and held every decision of the
    /// region, so the region's fresh classical closure, which those monotone
    /// rules derive from the decisions alone, lies inside it and cannot
    /// contradict (`UsedReplayEligibility.replay_consistent`). A Used replay
    /// of a region refuted afterwards would only repeat that closure; capture
    /// makes no attempt.
    Closed,
}

/// One candidate learning owner per worker, never inherited by a region.
#[derive(Debug, Default)]
struct LearningScratch {
    /// Learned rows of the carrier's owner; not cloned with region knowledge.
    explanations: ledger::Ledger,
    /// Atoms the carrier decided since its last matching step, recorded only
    /// while the ledger reads its occurrence index.
    decided: Vec<usize>,
    /// Row positions one matching step tests.
    match_rows: Vec<usize>,
    /// When true, a contradicted carrier does not capture a founded,
    /// conflict or bound row. Minimization probes set this so trial
    /// regions do not learn from their own refutation.
    skip_capture: bool,
    /// Bound-class rows, distinct from `explanations` so a bound visit
    /// cannot adopt a different class over the theory-class tier.
    bound: ledger::Ledger,
    /// When true, matching and conflict/bound capture use `bound`.
    /// Founded capture always uses `explanations`.
    using_bound: bool,
}

impl LearningScratch {
    fn current(&mut self) -> &mut ledger::Ledger {
        if self.using_bound {
            &mut self.bound
        } else {
            &mut self.explanations
        }
    }
}

impl NarrowingScratch {
    fn small_attempt<T, Q: Quota + ?Sized>(
        &mut self,
        cancellation: &Cancellation,
        work: &mut Meter<'_, Q>,
        absent: T,
        operation: impl FnOnce(
            &mut small::SmallScratch,
            &mut Meter<'_, Q>,
        ) -> Result<T, Failure<Q::Error>>,
    ) -> Metered<T, Failure<Q::Error>> {
        if let Some(small) = &mut self.small {
            return small.attempt(cancellation, work, operation);
        }
        let result = cancellation
            .poll()
            .map(|()| absent)
            .map_err(Failure::Stopped);
        work.refund();
        Metered { result, charged: 0 }
    }

    /// The size-specialized narrowings this walker made.
    #[must_use]
    pub fn small_statistics(&self) -> small::SmallStatistics {
        self.small
            .as_ref()
            .map_or_else(small::SmallStatistics::default, |small| small.statistics)
    }

    /// The size-specialized state, created on first use.
    fn small_scratch(&mut self) -> &mut small::SmallScratch {
        self.small.get_or_insert_with(Box::default)
    }

    /// Whether a size-specialized narrowing policy is in force: the measured
    /// default unless `ZETESIS_SMALL_REGIONS` (`off` disables it) or
    /// [`Self::set_small_policy`] names another.
    pub fn small_active(&mut self) -> bool {
        match &mut self.small {
            Some(small) => small.active(),
            None => small::SmallPolicy::environment().active(),
        }
    }

    /// Whether the walk should visit `region` after the others pending: a
    /// completion found outside it lies in another pending region.
    pub fn small_defers<Q: Quota + ?Sized>(
        &mut self,
        region: &Region,
        cancellation: &Cancellation,
        work: &mut Meter<'_, Q>,
    ) -> Metered<bool, Failure<Q::Error>> {
        self.small_attempt(cancellation, work, false, |small, work| {
            small.defers(region, work)
        })
    }

    /// An open atom whose split walks toward a completion the learned search
    /// found in `region`, if one is remembered.
    pub fn small_guide<Q: Quota + ?Sized>(
        &mut self,
        region: &Region,
        cancellation: &Cancellation,
        work: &mut Meter<'_, Q>,
    ) -> Metered<Option<usize>, Failure<Q::Error>> {
        self.small_attempt(cancellation, work, None, |small, work| {
            small.guide(region, work)
        })
    }

    /// Tell the size-specialized narrowing that the general narrowing refuted
    /// `region` (an adapting policy reads its size). Each decision word read uses
    /// the supplied account. The returned prefix survives refusal, and unused
    /// grants are refunded; an inactive adaptive policy performs no such reads.
    pub fn note_general_refutation<Q: Quota + ?Sized>(
        &mut self,
        region: &Region,
        cancellation: &Cancellation,
        work: &mut Meter<'_, Q>,
    ) -> Metered<(), Failure<Q::Error>> {
        self.small_attempt(cancellation, work, (), |small, work| {
            small.note_refuted(region, work)
        })
    }

    /// Say whether this walker is the one that runs the size-specialized
    /// learned search when only one may: a walk designates the walker that
    /// carries its depth-first order, so a walker that would hold up the
    /// start of parallel workers, or a second parallel worker, never builds
    /// the clausal encoding.
    pub fn designate_small_walker(&mut self, designated: bool) {
        self.small_scratch().designate(designated);
    }

    /// Count of idle peers: while it is nonzero the size-specialized learned
    /// search starts no search and ends a running one as spent, so its
    /// region is split and shared rather than held.
    pub fn yield_small_search_to(&mut self, idle: std::sync::Arc<std::sync::atomic::AtomicUsize>) {
        self.small_scratch().yield_to(idle);
    }

    /// Share one completion slot among a walk's walkers: a completion one
    /// walker's root probe finds steers every walker that adopts it.
    pub fn share_small_completions(&mut self, shared: std::sync::Arc<small::SharedCompletion>) {
        self.small_scratch().share_completions(shared);
    }

    /// Say whether the walk this scratch serves optimizes an objective, which
    /// keeps steering off unless the policy asks for it (`steer_objective`).
    pub fn note_small_objective(&mut self, present: bool) {
        self.small_scratch().note_objective(present);
    }

    /// Fix the size-specialized narrowing policy instead of reading it from
    /// the environment.
    pub fn set_small_policy(&mut self, policy: small::SmallPolicy) {
        self.small_scratch().set_policy(policy);
    }

    /// Retained scratch capacities, including owned leaf buffers; this value's
    /// own header is counted by its owner. Shared completion payload belongs
    /// to its walk owner. LOCAL map entries count addressable payload and owned
    /// rows; opaque allocator/control metadata and transient copies are excluded.
    #[must_use]
    pub fn retained_bytes(&self) -> u128 {
        (self.common.learned.capacity() + self.common.heads.capacity()) as u128
            * size_of::<usize>() as u128
            + self.common.nodes.capacity() as u128 * size_of::<(usize, bool)>() as u128
            + self.common.pending.capacity() as u128 * size_of::<u64>() as u128
            + (self.common.threshold_rows.capacity() + self.common.residual_rows.capacity()) as u128
                * size_of::<usize>() as u128
            + (self.common.pending_thresholds.capacity() + self.common.pending_residuals.capacity())
                as u128
                * size_of::<u64>() as u128
            + self.common.residual_suffix.capacity() as u128 * size_of::<i128>() as u128
            + self.common.possible_sums.capacity() as u128 * size_of::<u64>() as u128
            + self.common.witnesses.retained_bytes()
            + self.common.founded.retained_bytes()
            + self.arithmetic.allocated_bytes()
            + self.learning.explanations.retained_bytes()
            + self.learning.bound.retained_bytes()
            + self
                .small
                .as_ref()
                .map_or(0, |small| small.retained_bytes())
            + (self.learning.decided.capacity() + self.learning.match_rows.capacity()) as u128
                * size_of::<usize>() as u128
    }

    /// Seed this scratch's tier, the rows of `owner`'s carrier, from `store`:
    /// the store's rows of the owner's class join the tier by retention.
    /// Runs at a walk's boundary, never inside a narrowing; work is granted
    /// by `quota`. Exhausting the tier's sharing allowance ends seeding, not
    /// the run.
    pub fn seed_learning<Q: Quota + ?Sized>(
        &mut self,
        owner: &LearningOwner,
        store: &mut LearningStore,
        work: &mut Meter<'_, Q>,
    ) -> LearningAttempt<Failure<Q::Error>> {
        let before = work.charged();
        self.learning.explanations.prepare(owner);
        self.common.match_dirty = true;
        let result = self.learning.explanations.seed(store, work);
        work.refund();
        LearningAttempt {
            result,
            work: work.charged() - before,
        }
    }

    /// Deliver this scratch's tier to `store`: the rows learned or hit since
    /// the tier's last delivery that pass `owner`'s quality filter, under the
    /// owner's class. Runs at a walk's boundary, never inside a narrowing;
    /// work is granted by `quota`. Exhausting the tier's sharing allowance
    /// ends delivery, not the run.
    pub fn deliver_learning<Q: Quota + ?Sized>(
        &mut self,
        owner: &LearningOwner,
        store: &mut LearningStore,
        work: &mut Meter<'_, Q>,
    ) -> LearningAttempt<Failure<Q::Error>> {
        let before = work.charged();
        self.learning.explanations.prepare(owner);
        let result = self.learning.explanations.deliver(store, work);
        work.refund();
        LearningAttempt {
            result,
            work: work.charged() - before,
        }
    }

    /// Rows this scratch's tier holds.
    #[must_use]
    pub fn learned_rows(&self) -> usize {
        self.learning.explanations.len()
    }

    /// Rows this scratch's tier evicted over its life.
    #[must_use]
    pub fn learned_evictions(&self) -> u64 {
        self.learning.explanations.evicted()
    }

    /// Seed the bound-class ledger from `store` under `owner`.
    pub fn seed_bound_learning<Q: Quota + ?Sized>(
        &mut self,
        owner: &LearningOwner,
        store: &mut LearningStore,
        work: &mut Meter<'_, Q>,
    ) -> LearningAttempt<Failure<Q::Error>> {
        let before = work.charged();
        self.learning.bound.prepare(owner);
        self.common.match_dirty = true;
        let result = self.learning.bound.seed(store, work);
        work.refund();
        LearningAttempt {
            result,
            work: work.charged() - before,
        }
    }

    /// Deliver the bound-class ledger to `store` under `owner`.
    pub fn deliver_bound_learning<Q: Quota + ?Sized>(
        &mut self,
        owner: &LearningOwner,
        store: &mut LearningStore,
        work: &mut Meter<'_, Q>,
    ) -> LearningAttempt<Failure<Q::Error>> {
        let before = work.charged();
        self.learning.bound.prepare(owner);
        let result = self.learning.bound.deliver(store, work);
        work.refund();
        LearningAttempt {
            result,
            work: work.charged() - before,
        }
    }

    /// Rows the bound-class ledger holds.
    #[must_use]
    pub fn bound_rows(&self) -> usize {
        self.learning.bound.len()
    }

    /// Bound-class evictions over this scratch's life.
    #[must_use]
    pub fn bound_evictions(&self) -> u64 {
        self.learning.bound.evicted()
    }

    /// Peak bytes of either class ledger on this scratch, including capture
    /// workspace already recorded on each ledger.
    #[must_use]
    pub fn learning_peak_bytes(&self) -> u128 {
        self.learning
            .explanations
            .peak_bytes()
            .max(self.learning.bound.peak_bytes())
    }

    /// Direct matching and conflict/bound capture at the bound-class ledger
    /// until [`Self::unbind_bound_ledger`]. Founded capture stays on the
    /// theory-class ledger.
    pub fn bind_bound_ledger(&mut self) {
        self.learning.using_bound = true;
    }

    /// Restore theory-class matching and capture after a bound visit.
    pub fn unbind_bound_ledger(&mut self) {
        self.learning.using_bound = false;
    }
}

impl CommonScratch {
    /// Every classical queue is empty. The knowledge is classically closed
    /// unless an optional possible-sum check declined earlier in this
    /// narrowing.
    fn reach_classical_fixed_point(&mut self) {
        if self.classical_closure == ClassicalClosure::Open {
            self.classical_closure = ClassicalClosure::Closed;
        }
    }

    /// An optional possible-sum check declined. Once the knowledge was
    /// closed, a later decline cannot reopen what that moment showed.
    fn decline_possible_sum(&mut self) {
        if self.classical_closure == ClassicalClosure::Open {
            self.classical_closure = ClassicalClosure::Short;
        }
    }

    /// Discard every entry, keeping the capacity, for a narrowing over
    /// `atoms` atoms.
    fn prepare(&mut self, atoms: usize) {
        self.classical_closure = ClassicalClosure::Open;
        self.witnesses.clear();
        for &atom in &self.heads {
            self.pending.remove(atom);
        }
        for &row in &self.threshold_rows {
            self.pending_thresholds.remove(row);
        }
        for &row in &self.residual_rows {
            self.pending_residuals.remove(row);
        }
        self.learned.clear();
        self.nodes.clear();
        self.heads.clear();
        self.threshold_rows.clear();
        self.residual_rows.clear();
        self.residual_suffix.clear();
        self.possible_sums.storage_mut().clear();
        if self.pending.len() < flag_words(atoms) {
            self.pending.storage_mut().resize(flag_words(atoms), 0);
        }
    }

    /// Reserve each original-subject worklist only when its route is present.
    /// At most one entry per row is pending; enqueueing never allocates.
    /// Frozen subjects never request either additional worklist.
    fn prepare_thresholds(&mut self, rows: usize) -> Result<(), Stop> {
        Self::prepare_rows(&mut self.threshold_rows, &mut self.pending_thresholds, rows)
    }

    fn prepare_residuals(&mut self, rows: usize) -> Result<(), Stop> {
        Self::prepare_rows(&mut self.residual_rows, &mut self.pending_residuals, rows)
    }

    fn prepare_rows(
        entries: &mut Vec<usize>,
        pending: &mut Words<u64>,
        rows: usize,
    ) -> Result<(), Stop> {
        entries
            .try_reserve_exact(rows.saturating_sub(entries.len()))
            .map_err(|_| Stop::Allocation)?;
        let words = flag_words(rows);
        let pending = pending.storage_mut();
        if pending.len() < words {
            pending
                .try_reserve_exact(words - pending.len())
                .map_err(|_| Stop::Allocation)?;
            pending.resize(words, 0);
        }
        Ok(())
    }

    /// Requirement transport retains its own insertion order. Each producer
    /// then runs `threshold_row`, which separately marks eligible arithmetic.
    fn queue_threshold(&mut self, row: usize) {
        Self::queue_row(&mut self.threshold_rows, &mut self.pending_thresholds, row);
    }

    /// Condition changes request only arithmetic, not prefix or bridge walks.
    /// Mandatory waves coalesce into one check of their drained row state.
    /// Residual decisions return through those waves before a row is rechecked.
    fn queue_residual(&mut self, row: usize) {
        Self::queue_row(&mut self.residual_rows, &mut self.pending_residuals, row);
    }

    fn queue_row(entries: &mut Vec<usize>, pending: &mut Words<u64>, row: usize) {
        if !pending.contains(row) {
            pending.insert(row);
            entries.push(row);
        }
    }

    fn next_threshold(&mut self) -> Option<usize> {
        Self::next_row(&mut self.threshold_rows, &mut self.pending_thresholds)
    }

    fn next_residual(&mut self) -> Option<usize> {
        Self::next_row(&mut self.residual_rows, &mut self.pending_residuals)
    }

    fn next_row(entries: &mut Vec<usize>, pending: &mut Words<u64>) -> Option<usize> {
        let row = entries.pop()?;
        pending.remove(row);
        Some(row)
    }

    /// Queue the atom's support recheck unless one is already pending. Its
    /// supporters only fall as knowledge grows, so the pending recheck,
    /// made with the later knowledge, derives what this one would have.
    // Hot in the narrowing's closure; the hint measured to pay.
    #[inline]
    fn queue_recheck(&mut self, atom: usize) {
        if !self.pending.contains(atom) {
            self.pending.insert(atom);
            self.heads.push(atom);
        }
    }

    /// The next atom to recheck, no longer pending: a support change during
    /// or after its recheck queues it again.
    // Hot in the narrowing's closure; the hint measured to pay.
    #[inline]
    fn next_recheck(&mut self) -> Option<usize> {
        let atom = self.heads.pop()?;
        self.pending.remove(atom);
        Some(atom)
    }
}

/// One narrowing's state: a region's knowledge and the walker's worklists,
/// borrowed together while the call narrows the region toward the joint fixed
/// point of its subjects (`Algebra.Closed`, `Algebra.joint`). This is search
/// narrowing, distinct from grounding's possible-support fixed point
/// (`Least`, `ComponentClosure`).
struct NarrowingState<
    'a,
    W,
    C: ReadingClass = AnswerSetsSought,
    H: reason_hooks::Hooks = reason_hooks::NoLog,
> {
    known: KnownMut<'a, W>,
    lists: &'a mut CommonScratch,
    learning: C::Learning<'a>,
    hooks: H,
}

/// Disjoint word views of one knowledge for a narrowing. Mask boundaries are
/// checked once; the transparent views retain the same borrowed slices and
/// inline bit operations, with no extra allocation or extent metadata.
struct KnownMut<'a, C> {
    sure: Words<u64, &'a mut [u64]>,
    never: Words<u64, &'a mut [u64]>,
    atom_sure: Words<u64, &'a mut [u64]>,
    atom_never: Words<u64, &'a mut [u64]>,
    /// Region decisions already incorporated into the closure.
    seen: Words<u64, &'a mut [u64]>,
    /// A processed absorbing operand: true for OR, false for AND.
    witnessed: Words<u64, &'a mut [u64]>,
    /// Read and counted only through the narrowing's hooks.
    neutral_operands: reason_hooks::NeutralCounts<'a, C>,
    unknown: &'a mut Counters<C>,
    thresholds: &'a mut [thresholds::State],
    seeded: &'a mut bool,
    founded_closed: &'a mut bool,
    support_progress: &'a mut support::Progress,
    shortened: &'a mut bool,
}

impl<C> Known<C> {
    fn borrow(&mut self) -> KnownMut<'_, C> {
        let [sure, never, atom_sure, atom_never, seen, witnessed] = self.masks.split();
        KnownMut {
            sure,
            never,
            atom_sure,
            atom_never,
            seen,
            witnessed,
            neutral_operands: reason_hooks::NeutralCounts::new(&mut self.neutral_operands),
            unknown: &mut self.unknown,
            thresholds: &mut self.thresholds,
            seeded: &mut self.seeded,
            founded_closed: &mut self.founded_closed,
            support_progress: &mut self.support_progress,
            shortened: &mut self.shortened,
        }
    }
}

/// What a step of the closure did. Contradiction is terminal: subsequent
/// propagation cannot restore the region, so its knowledge and pending events
/// are discarded instead of completing dependent work.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Unchanged,
    Changed,
    /// A node or atom became known both to hold and to fail.
    Contradiction,
}

impl Step {
    /// Combine completed results. Arguments are evaluated eagerly, so a caller
    /// must return a contradiction before starting another operation.
    fn join(self, other: Self) -> Self {
        match (self, other) {
            (Self::Contradiction, _) | (_, Self::Contradiction) => Self::Contradiction,
            (Self::Changed, _) | (_, Self::Changed) => Self::Changed,
            (Self::Unchanged, Self::Unchanged) => Self::Unchanged,
        }
    }
}

/// The number of 64-bit words a bitset over `n` flags needs.
const fn flag_words(n: usize) -> usize {
    n.div_ceil(64)
}

/// Whether flag `index` is set in a bitset.
#[inline]
fn bit(mask: &[u64], index: usize) -> bool {
    Words::<u64, _>::new(mask).contains(index)
}

fn learn(
    known: &mut Words<u64, &mut [u64]>,
    opposite: &Words<u64, &mut [u64]>,
    index: usize,
) -> Step {
    let (word, flag) = Words::<u64>::locate(index);
    if known[word] & flag != 0 {
        Step::Unchanged
    } else if opposite[word] & flag != 0 {
        Step::Contradiction
    } else {
        known[word] |= flag;
        Step::Changed
    }
}

impl<C: Count> Known<C> {
    fn empty(nodes: usize, chains: usize, unknown: Counters<C>) -> Self {
        Self {
            masks: Masks::empty(nodes, unknown.len(), chains),
            neutral_operands: Counters::zeros(chains),
            unknown,
            thresholds: Box::default(),
            seeded: false,
            founded_closed: false,
            support_progress: support::Progress::default(),
            shortened: false,
        }
    }
}

// The closure's small accessors carry inline hints: hot in the narrowing,
// left out of line by the compiler, and measured to pay on the candidate
// generation's retired instructions.
impl<W: Count, C: ReadingClass, H: reason_hooks::Hooks> NarrowingState<'_, W, C, H> {
    /// A node learns to hold; it is revisited if that is new.
    // Hot in the narrowing's closure; the hint measured to pay.
    #[inline]
    fn sure(&mut self, index: usize) -> Step {
        let step = learn(&mut self.known.sure, &self.known.never, index);
        if step == Step::Changed {
            self.lists.nodes.push((index, true));
        }
        step
    }

    /// A node learns to fail; it is revisited if that is new.
    // Hot in the narrowing's closure; the hint measured to pay.
    #[inline]
    fn never(&mut self, index: usize) -> Step {
        let step = learn(&mut self.known.never, &self.known.sure, index);
        if step == Step::Changed {
            if !H::BOUNDED {
                self.lists.founded.record_false(index);
                if *self.known.founded_closed && self.lists.founded.may_affect_body(index) {
                    *self.known.founded_closed = false;
                }
            }
            self.lists.nodes.push((index, false));
        }
        step
    }

    /// An atom learns to hold or to fail, and every unmasked node carrying
    /// it learns the same. Masked occurrences remain falsum independently
    /// of the tested interpretation. A newly held atom has its support
    /// rechecked when producers are known.
    fn atom<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        producers: Option<&Producers>,
        frozen: Option<&[bool]>,
        atom: usize,
        value: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let present = if value {
            self.known.atom_sure.contains(atom)
        } else {
            self.known.atom_never.contains(atom)
        };
        let opposite = if value {
            self.known.atom_never.contains(atom)
        } else {
            self.known.atom_sure.contains(atom)
        };
        if opposite && !present {
            self.hooks.reason(work, |log, event, facts| {
                log.rule(
                    facts.contradiction(),
                    &[facts.atom(atom, value), facts.atom(atom, !value)],
                    event,
                )
            })?;
        }
        if !H::BOUNDED && !present && !opposite {
            self.hooks.queue(
                self.lists.learned.len(),
                self.lists.learned.capacity(),
                work,
            )?;
        }
        let step = if value {
            learn(&mut self.known.atom_sure, &self.known.atom_never, atom)
        } else {
            learn(&mut self.known.atom_never, &self.known.atom_sure, atom)
        };
        if step != Step::Changed {
            return Ok(step);
        }
        if !H::BOUNDED && !value && !self.lists.founded.has_projection() {
            *self.known.founded_closed = false;
        }
        // Only ordinary narrowing publishes newly learned decisions back to
        // the Region. Bounded replay consumes the verdict and reason cones;
        // its immutable input region never drains this publication queue.
        if !H::BOUNDED {
            self.lists.learned.push(atom);
        }
        if let Some(learning) = self.learning.state_mut()
            && self.lists.matching
        {
            self.lists.match_dirty = true;
            if learning.current().records_decisions() {
                learning.decided.push(atom);
            }
        }
        let mut step = step;
        for &node in &index.atom_nodes[atom] {
            if H::BOUNDED {
                self.hooks.visit(work)?;
            }
            if !H::BOUNDED && !value {
                self.lists.founded.record_false(node);
            }
            // A false output-only atom removes only itself from the old upper
            // closure. Every included occurrence conservatively invalidates,
            // including an occurrence already blocked before this atom event.
            if !H::BOUNDED
                && !value
                && *self.known.founded_closed
                && self.lists.founded.may_affect_body(node)
            {
                *self.known.founded_closed = false;
            }
            if frozen.is_some_and(|truth| !truth[node]) {
                continue;
            }
            step = step.join(self.node_from(node, value, work, |rule, event, facts| {
                rule.include(facts.atom(atom, value), event)
            })?);
            if step == Step::Contradiction {
                return Ok(step);
            }
        }
        if value && producers.is_some() {
            self.lists.queue_recheck(atom);
        }
        Ok(step)
    }

    /// Close the knowledge from the region's decisions, falsum and the
    /// roots. Node events follow new bits or initial seeds. Original threshold
    /// row events follow strictly tighter requirements from the finite set of
    /// native and linked Boolean bounds, or processed condition events. A
    /// residual divisibility check runs only after all mandatory queues drain.
    /// Its forced conditions return through those same queues before another
    /// arithmetic check. Every new wave fixes a previously open condition,
    /// so residual forcing terminates; Boolean chains retain their counters.
    fn close<Q: Quota + ?Sized>(
        &mut self,
        subject: Context<'_, C>,
        index: &Narrower,
        region: &Region,
        work: &mut Meter<'_, Q>,
        statistics: &mut NarrowingStatistics,
    ) -> Result<Step, H::Error<Q::Error>> {
        let theory = subject.theory();
        let producers = subject.producers();
        let frozen = subject.frozen();
        self.prepare_event_queues(index, frozen, work)?;
        let nodes = theory.view();
        let mut step = Step::Unchanged;
        if !*self.known.seeded {
            for node in 0..nodes.len() {
                if H::BOUNDED {
                    self.hooks.visit(work)?;
                }
                if index.absorbed[node] {
                    continue;
                }
                let falsum = matches!(
                    nodes.node(node).map_err(|_| Stop::InvalidProgram)?,
                    NodeView::False
                ) || frozen.is_some_and(|truth| !truth[node]);
                if falsum {
                    step = step.join(self.node_axiom(node, false, work)?);
                    if step == Step::Contradiction {
                        return Ok(step);
                    }
                }
            }
            step = step.join(self.seed_extrema(index, frozen, work)?);
            if step == Step::Contradiction {
                return Ok(step);
            }
            step = step.join(self.seed_thresholds(index, frozen, work)?);
            if step == Step::Contradiction {
                return Ok(step);
            }
            for &root in theory.roots() {
                if H::BOUNDED {
                    self.hooks.visit(work)?;
                }
                step = step.join(self.node_axiom(root, true, work)?);
                if step == Step::Contradiction {
                    return Ok(step);
                }
            }
            if producers.is_some() {
                for atom in 0..theory.atom_count() {
                    self.lists.queue_recheck(atom);
                }
            }
            *self.known.seeded = true;
        }
        // Move only the disjoint seen borrow so the iterator leaves
        // `self.atom` free to update the other masks. No words are copied.
        let mut seen = std::mem::replace(&mut self.known.seen, Words::new(&mut []));
        let incorporated: Result<(), H::Error<Q::Error>> = (|| {
            if H::BOUNDED {
                let (held, cut) = region.decision_words();
                'words: for (word, (&held, &cut)) in held.iter().zip(cut).enumerate() {
                    self.hooks.visit(work)?;
                    let prior = seen.get(word).copied().unwrap_or(0);
                    for offset in Words::<u64>::bits((held | cut) & !prior) {
                        self.hooks.visit(work)?;
                        let atom = word * 64 + offset;
                        let value = held & (1u64 << offset) != 0;
                        step = step
                            .join(self.assumed_atom(index, producers, frozen, atom, value, work)?);
                        if step == Step::Contradiction {
                            break 'words;
                        }
                    }
                }
            } else {
                for (atom, value) in region.decided_since(&seen) {
                    step =
                        step.join(self.assumed_atom(index, producers, frozen, atom, value, work)?);
                    if step == Step::Contradiction {
                        break;
                    }
                }
            }
            if step != Step::Contradiction {
                if H::BOUNDED {
                    let (held, cut) = region.decision_words();
                    for (word, (&held, &cut)) in seen.iter_mut().zip(held.iter().zip(cut)) {
                        self.hooks.visit(work)?;
                        *word = held | cut;
                    }
                } else {
                    region.snapshot_decided(&mut seen);
                }
            }
            Ok(())
        })();
        self.known.seen = seen;
        incorporated?;
        if step == Step::Contradiction {
            return Ok(step);
        }
        self.close_events(subject, index, work, statistics)
    }

    /// Prepare the existing relation, residual and witness event queues before
    /// any seed is read. Bounded replay checks retained capacity without growth.
    fn prepare_event_queues<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        frozen: Option<&[bool]>,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), H::Error<Q::Error>> {
        if frozen.is_none() {
            if index.thresholds.has_relations() {
                if H::BOUNDED {
                    self.hooks.visit(work)?;
                    let rows = index.thresholds.rows.len();
                    if self.lists.threshold_rows.capacity() < rows
                        || self.lists.pending_thresholds.len() < flag_words(rows)
                    {
                        return Err(H::declined(reasons::Decline::Capacity));
                    }
                } else {
                    self.lists.prepare_thresholds(index.thresholds.rows.len())?;
                }
            }
            if index.thresholds.has_residuals() {
                if H::BOUNDED {
                    self.hooks.visit(work)?;
                    let rows = index.thresholds.rows.len();
                    if self.lists.residual_rows.capacity() < rows
                        || self.lists.pending_residuals.len() < flag_words(rows)
                    {
                        return Err(H::declined(reasons::Decline::Capacity));
                    }
                } else {
                    self.lists.prepare_residuals(index.thresholds.rows.len())?;
                }
            }
        }
        if !index.witness_chains.is_empty() && (frozen.is_none() || !index.extrema.is_empty()) {
            self.lists
                .witnesses
                .prepare_dirty_with(index.chains.len(), work, &mut self.hooks)?;
        }
        Ok(())
    }

    /// Drain ordinary events before testing possible foundedness. New cuts
    /// reenter those same queues; contradiction stops either phase immediately.
    fn close_events<Q: Quota + ?Sized>(
        &mut self,
        subject: Context<'_, C>,
        index: &Narrower,
        work: &mut Meter<'_, Q>,
        statistics: &mut NarrowingStatistics,
    ) -> Result<Step, H::Error<Q::Error>> {
        let theory = subject.theory();
        let producers = subject.producers();
        let frozen = subject.frozen();
        loop {
            let step = if let Some((node, value)) = self.lists.nodes.pop() {
                statistics.propagations += 1;
                self.revisit(subject, index, node, value, work)?
            } else if frozen.is_none()
                && let Some(row) = self.lists.next_threshold()
            {
                debug_assert!(
                    frozen.is_none(),
                    "only original rows transport requirements"
                );
                statistics.propagations += 1;
                self.threshold_requirements(index, row, work)?
            } else if let Some(chain) = self.lists.witnesses.next_dirty() {
                statistics.propagations += 1;
                self.witness_changed(index, chain, frozen, work)?
            } else if let Some(atom) = self.lists.next_recheck() {
                statistics.propagations += 1;
                let producers =
                    producers.expect("a support recheck is queued only when producers are known");
                let before = work.charged();
                let result = self.recheck(index, producers, atom, work);
                statistics.support_work += work.charged() - before;
                result?
            } else if frozen.is_none()
                && let Some(row) = self.lists.next_residual()
            {
                debug_assert!(frozen.is_none(), "only original rows check residual sums");
                statistics.propagations += 1;
                let step = self.threshold_residual(index, row, work)?;
                if step == Step::Unchanged {
                    self.threshold_possible_sums(index, row, work)?
                } else {
                    step
                }
            } else if self
                .learning
                .state()
                .is_some_and(|_| self.lists.matching && self.lists.match_dirty)
            {
                self.lists.reach_classical_fixed_point();
                // Learned rows read the carrier's knowledge with or without
                // producers, before possible foundedness tests it.
                let before = work.charged();
                let matched =
                    self.match_rows(index, producers, work, &mut statistics.support_explanations);
                statistics.support_explanations.work += work.charged() - before;
                matched?
            } else if let Some(producers) = producers {
                debug_assert!(frozen.is_none(), "only original subjects have producers");
                self.lists.reach_classical_fixed_point();
                let before = work.charged();
                let explanation_work = statistics.support_explanations.work;
                let result = self.founded(
                    theory,
                    index,
                    producers,
                    work,
                    &mut statistics.support_explanations,
                );
                statistics.founded_work += work.charged()
                    - before
                    - (statistics.support_explanations.work - explanation_work);
                let founded = result?;
                if founded == Step::Unchanged {
                    return Ok(Step::Changed);
                }
                founded
            } else {
                return Ok(Step::Changed);
            };
            if step == Step::Contradiction {
                return Ok(step);
            }
        }
    }

    /// Every stable completion lies inside the possible founded closure. Cuts
    /// are published only after that closure completes, then ordinary events
    /// propagate them. Held atoms outside it refute the region. Candidate-only
    /// restrictions and frozen-reduct subjects supply no producer inventory.
    fn founded<Q: Quota + ?Sized>(
        &mut self,
        theory: &Theory,
        index: &Narrower,
        producers: &Producers,
        work: &mut Meter<'_, Q>,
        explanations: &mut SupportExplanationStatistics,
    ) -> Result<Step, H::Error<Q::Error>> {
        if *self.known.founded_closed
            || !self.lists.founded.needed(theory, index, producers, work)?
        {
            return Ok(Step::Unchanged);
        }
        self.lists.founded.complete(
            theory,
            index,
            producers,
            &self.known.never,
            &self.known.atom_never,
            work,
        )?;
        let before = work.charged();
        let captured = self.remember_unsupported(theory, index, producers, work, explanations);
        explanations.work += work.charged() - before;
        captured?;
        // A retained row is matched before the next founded pass.
        if self.learning.state().is_some() && self.lists.matching {
            self.lists.match_dirty = true;
        }
        let mut step = Step::Unchanged;
        for word in 0..self.lists.founded.publication_words() {
            self.hooks.visit(work)?;
            let missing = self
                .lists
                .founded
                .missing_in_word(word, self.known.atom_never[word]);
            let mut missing = Words::<u64>::bits(missing);
            while let Some(bit) = missing.next_with(|| work.tick())? {
                let atom = word * 64 + bit;
                step = step.join(self.atom(index, Some(producers), None, atom, false, work)?);
                if step == Step::Contradiction {
                    return Ok(step);
                }
            }
        }
        if step == Step::Changed {
            // Every remaining uncut cyclic head now belongs to the completed
            // possible set. Direct publication erased only absent heads; it
            // cannot change that least closure. Collect ordinary false events
            // from this boundary, before the surrounding closure drains them.
            self.lists.founded.begin_after_publication(theory, work)?;
        }
        // A changed pass still requires ordinary propagation and another
        // founded check before completion can be inherited. Interrupted or
        // contradictory publication never rearms local replay.
        *self.known.founded_closed = step == Step::Unchanged;
        Ok(step)
    }

    fn remember_unsupported<Q: Quota + ?Sized>(
        &mut self,
        theory: &Theory,
        index: &Narrower,
        producers: &Producers,
        work: &mut Meter<'_, Q>,
        explanations: &mut SupportExplanationStatistics,
    ) -> Result<(), H::Error<Q::Error>> {
        let Some(learning) = self.learning.state_mut() else {
            return Ok(());
        };
        if !self.lists.matching || learning.skip_capture || !learning.explanations.can_capture() {
            return Ok(());
        }
        // Prefer a direct contradiction. If none is present, capture one new
        // cut from the completed pass. Nothing is published during discovery:
        // this pass's outputs cannot become their own boundary premises.
        let mut start = None;
        for word in 0..self.lists.founded.publication_words() {
            if !learning.explanations.capture_read(work)? {
                // Discovery did not finish, so even the first open head must
                // wait: a later held head would have priority.
                return Ok(());
            }
            let missing = self
                .lists
                .founded
                .missing_in_word(word, self.known.atom_never[word]);
            let held_missing = missing & self.known.atom_sure[word];
            if let Some(bit) = Words::<u64>::bits(held_missing).next() {
                start = Some(word * 64 + bit);
                break;
            }
            if start.is_none() {
                start = Words::<u64>::bits(missing)
                    .next()
                    .map(|bit| word * 64 + bit);
            }
        }
        if let Some(atom) = start {
            learning.explanations.capture(
                founded::explanations::Input {
                    theory,
                    index,
                    producers,
                    completed: &self.lists.founded,
                    atom_sure: Words::new(&self.known.atom_sure[..]),
                    atom_never: Words::new(&self.known.atom_never[..]),
                },
                atom,
                work,
                explanations,
            )?;
        }
        Ok(())
    }

    /// Read learned rows as a filter over the carrier's signed atom masks:
    /// every row while the tier is small, at the narrowing's first step and
    /// after the rows changed, otherwise the rows the occurrence index gives
    /// for the atoms decided since the last step. Consequences enter the
    /// existing event queues and preserve their order; decisions they make
    /// are recorded for the next step.
    fn match_rows<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        producers: Option<&Producers>,
        work: &mut Meter<'_, Q>,
        counts: &mut SupportExplanationStatistics,
    ) -> Result<Step, H::Error<Q::Error>> {
        let Some(learning) = self.learning.state_mut() else {
            return Ok(Step::Unchanged);
        };
        self.lists.match_dirty = false;
        let mut rows = std::mem::take(&mut learning.match_rows);
        let decided = std::mem::take(&mut learning.decided);
        let gathered = learning.current().candidates(&decided, &mut rows, work);
        learning.decided = decided;
        learning.decided.clear();
        let result = gathered
            .map_err(H::Error::<Q::Error>::from)
            .and_then(|()| self.match_candidates(&rows, index, producers, work, counts));
        self.learning
            .state_mut()
            .expect("matching has a candidate capability")
            .match_rows = rows;
        result
    }

    fn match_candidates<Q: Quota + ?Sized>(
        &mut self,
        rows: &[usize],
        index: &Narrower,
        producers: Option<&Producers>,
        work: &mut Meter<'_, Q>,
        counts: &mut SupportExplanationStatistics,
    ) -> Result<Step, H::Error<Q::Error>> {
        let mut step = Step::Unchanged;
        for &row in rows {
            match self
                .learning
                .state_mut()
                .expect("matching has a candidate capability")
                .current()
                .deduction(row, &self.known.atom_sure, &self.known.atom_never, work)?
            {
                ledger::Deduction::None => continue,
                ledger::Deduction::Require { atom, value } => {
                    let forced = self.atom(index, producers, None, atom, value, work)?;
                    self.learning
                        .state_mut()
                        .expect("matching has a candidate capability")
                        .current()
                        .hit(row);
                    counts.forced += 1;
                    counts.matched += 1;
                    step = step.join(forced);
                    if step == Step::Contradiction {
                        return Ok(step);
                    }
                    continue;
                }
                ledger::Deduction::ForceOutputs => {}
            }
            let mut changed = false;
            let mut outputs = ledger::OutputCursor::default();
            while let Some((atom, present)) = self
                .learning
                .state_mut()
                .expect("matching has a candidate capability")
                .current()
                .next_publication_output(
                    row,
                    &mut outputs,
                    &self.known.atom_sure,
                    &self.known.atom_never,
                    work,
                )?
            {
                let (agrees, opposes) = if present {
                    (&*self.known.atom_sure, &*self.known.atom_never)
                } else {
                    (&*self.known.atom_never, &*self.known.atom_sure)
                };
                if bit(opposes, atom) {
                    self.learning
                        .state_mut()
                        .expect("matching has a candidate capability")
                        .current()
                        .hit(row);
                    counts.matched += 1;
                    counts.refuted += 1;
                    return Ok(Step::Contradiction);
                }
                if !bit(agrees, atom) {
                    step = step.join(self.atom(index, producers, None, atom, present, work)?);
                    // Founded rows' absences are cuts; no source yet learns a
                    // required presence, which counts only as a match.
                    counts.cut += u64::from(!present);
                    changed = true;
                }
            }
            if changed {
                self.learning
                    .state_mut()
                    .expect("matching has a candidate capability")
                    .current()
                    .hit(row);
                counts.matched += 1;
            }
        }
        Ok(step)
    }

    /// A node that learned something teaches its operands, and lets each
    /// parent learn from it: a chain by a neutral count or absorbing witness,
    /// an implication from this event and its other operand. A known implication can then
    /// teach the remaining open operand. A node false
    /// under a frozen mask is falsum in the reduct, a constant with no
    /// operands: it teaches nothing and learns nothing from them, and a
    /// parent under the mask likewise. A newly false body wakes its heads
    /// here, once for its false-node event. All node events run before support
    /// rechecks, so repeated teaching of a known parent needs no body scan.
    /// Closed inherited knowledge already completed these wakeups; a refused
    /// closure is abandoned with its pending events. Once this event proves a
    /// contradiction, no remaining neighbour can restore the region; leave its
    /// unread tail uncharged and abandon the knowledge with the region.
    fn revisit<Q: Quota + ?Sized>(
        &mut self,
        subject: Context<'_, C>,
        index: &Narrower,
        node: usize,
        value: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        self.hooks.visit(work)?;
        let theory = subject.theory();
        let frozen = subject.frozen();
        let nodes = theory.view();
        let masked = |node: usize| frozen.is_some_and(|truth| !truth[node]);
        // Used replay returns only a classical verdict and never selects a
        // split. Its abandoned ranking cells stay untouched; semantic neutral
        // counts and all propagation below still follow the ordinary kernel.
        if !H::BOUNDED {
            for &atom in &index.atom_operands[node] {
                self.known.unknown.decrement(atom);
            }
            if let Some(chain) = index.chain_of[node] {
                let chain = &index.chains[chain_position(chain)];
                if chain.ordinal() {
                    for &operand in chain.leaves(&index.extrema) {
                        self.hooks.visit(work)?;
                        if let NodeView::Atom(atom) =
                            nodes.node(operand).map_err(|_| Stop::InvalidProgram)?
                        {
                            self.known.unknown.decrement(atom);
                        }
                    }
                }
            }
        }
        let mut step = Step::Unchanged;
        if !masked(node) {
            step = step.join(self.teach_operands(subject, index, node, work)?);
            if step == Step::Contradiction {
                return Ok(step);
            }
            if !value && let Some(producers) = subject.producers() {
                for &producer in &producers.by_body[node] {
                    for &head in &producers.rules[producer].heads {
                        self.lists.queue_recheck(head);
                    }
                }
            }
        }
        step = step.join(self.threshold_condition(index, node, value, frozen, work)?);
        if step == Step::Contradiction {
            return Ok(step);
        }
        for parent in index.logical_parents(node) {
            self.hooks.visit(work)?;
            if masked(parent) {
                continue;
            }
            step = step.join(if let Some(chain) = index.chain_of[parent] {
                let chain = chain_position(chain);
                // A processed absorbing operand already settled this root.
                // Its neutral count and witness notices cannot teach anything
                // further. Keep this parent visit and every other event: node
                // truth, support wakeups and split ranking remain independent.
                if self.known.witnessed.contains(chain) {
                    continue;
                }
                let step = self.operand_changed(index, chain, node, value, work)?;
                // An absorbing operand supplies a witness and settles its root.
                // Neither relay nor an expanded unit obligation remains.
                if step != Step::Contradiction
                    && value != index.chains[chain].disjunction
                    && witnesses::participates(index, chain)
                    && self.needs_witness_notification(index, chain, frozen)
                {
                    self.lists
                        .witnesses
                        .queue_dirty_with(chain, work, &mut self.hooks)?;
                }
                step
            } else {
                self.revisit_implication(nodes, parent, node, value, work)?
            });
            if step == Step::Contradiction {
                return Ok(step);
            }
        }
        Ok(step)
    }

    /// A chain learns from an operand that became known: one more operand
    /// holds or fails. A disjunction holds with one, fails with all, and a
    /// disjunction known to hold with all but one failing forces that one;
    /// a conjunction dually (`disj_chain_sure`, `disj_chain_never`,
    /// `disj_chain_unit` and the conjunction laws).
    fn operand_changed<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        chain: usize,
        changed: usize,
        value: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let source = &index.chains[chain];
        let (disjunction, root) = (source.disjunction, source.root);
        let operands = source.leaves(&index.extrema);
        let total = operands.len();
        if value == disjunction {
            self.known.witnessed.insert(chain);
            return self.node_from_node(root, disjunction, changed, value, work);
        }
        let neutral = self
            .known
            .neutral_operands
            .count(&mut self.hooks, chain, work)?;
        // An operand settled and two or more members remain: the open
        // operands, and the chain's own truth while that is unknown. This is
        // what the split ranking weighs (`preference`).
        let root_known = self.known.sure.contains(root) || self.known.never.contains(root);
        if neutral + usize::from(root_known) < total {
            *self.known.shortened = true;
        }
        Ok(match disjunction {
            true if neutral == total => self.chain_from_all(index, chain, false, work)?,
            true if self.known.sure.contains(root) && neutral + 1 == total => {
                self.unit(index, chain, work)?
            }
            false if neutral == total => self.chain_from_all(index, chain, true, work)?,
            false if self.known.never.contains(root) && neutral + 1 == total => {
                self.unit(index, chain, work)?
            }
            _ => Step::Unchanged,
        })
    }

    /// The one operand of a chain not yet known learns what the chain's
    /// own knowledge leaves it: to hold, in a disjunction known to hold
    /// whose others fail; to fail, in a conjunction known to fail whose
    /// others hold. A counted witness already at the required polarity
    /// makes the scan redundant. Otherwise the operands are scanned once;
    /// a node's bit is set when it learns and counted when it is revisited,
    /// so the scan
    /// may find none, every operand being known with one count pending,
    /// and then the pending step decides the chain.
    fn unit<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let source = &index.chains[chain];
        let disjunction = source.disjunction;
        let operands = source.leaves(&index.extrema);
        // Callers have counted all but one operand at the opposite polarity.
        // A processed witness is therefore the sole possible target, already
        // known as required. Bits precede their events, but counts never do.
        if self.known.witnessed.contains(chain) {
            return Ok(Step::Unchanged);
        }
        for &operand in operands {
            self.hooks.visit(work)?;
            let open = if disjunction {
                !self.known.never.contains(operand)
            } else {
                !self.known.sure.contains(operand)
            };
            if open {
                return self.chain_unit(index, chain, operand, work);
            }
        }
        Ok(Step::Unchanged)
    }

    /// A known node teaches its operands what its knowledge leaves them and
    /// tells its atom. A chain known to hold forces its one
    /// open operand (disjunction) or every operand (conjunction); known to
    /// fail, every operand (disjunction) or its one open operand
    /// (conjunction).
    fn teach_operands<Q: Quota + ?Sized>(
        &mut self,
        subject: Context<'_, C>,
        index: &Narrower,
        node: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let theory = subject.theory();
        let producers = subject.producers();
        let frozen = subject.frozen();
        let nodes = theory.view();
        if let Some(chain) = index.chain_of[node] {
            // A chain link identifies an And/Or root. Its complete downward
            // rule is the chain's; the generic connective arms teach nothing.
            let chain = chain_position(chain);
            let step = self.teach_chain(index, chain, work)?;
            if step == Step::Contradiction {
                return Ok(step);
            }
            // This event already fixes the root, so only an expanded unit
            // obligation can remain; relay-only chains have nothing to teach.
            if witnesses::expands(index, chain)
                && self.needs_witness_notification(index, chain, frozen)
            {
                self.lists
                    .witnesses
                    .queue_dirty_with(chain, work, &mut self.hooks)?;
            }
            let step = step.join(self.extremum_order(index, chain, frozen, work)?);
            if step == Step::Contradiction {
                return Ok(step);
            }
            let step = step.join(self.equal_extremum_witnesses(index, chain, frozen, work)?);
            if step == Step::Contradiction || frozen.is_some() {
                return Ok(step);
            }
            return Ok(step.join(self.threshold_connective(
                index,
                chain,
                self.known.sure.contains(node),
                work,
            )?));
        }
        Ok(match nodes.node(node).expect("admitted node") {
            NodeView::Atom(atom) => {
                if self.known.sure.contains(node) {
                    // A held head blocks the other heads of its producers.
                    if let Some(producers) = producers
                        && producers.has_competing_heads
                    {
                        for &producer in &producers.by_head[atom] {
                            for &head in &producers.rules[producer].heads {
                                if head != atom {
                                    self.lists.queue_recheck(head);
                                }
                            }
                        }
                    }
                    self.atom_from_node(index, producers, frozen, atom, (node, true), work)?
                } else if self.known.never.contains(node) {
                    self.atom_from_node(index, producers, frozen, atom, (node, false), work)?
                } else {
                    Step::Unchanged
                }
            }
            NodeView::False if self.known.sure.contains(node) => self
                .contradiction_from(work, |rule, event, _| {
                    rule.include(reason_hooks::Facts::node(node, true), event)
                })?,
            NodeView::False | NodeView::And(..) | NodeView::Or(..) | NodeView::ExtremumCut(_) => {
                Step::Unchanged
            }
            NodeView::Implies(a, b) => self.teach_implication(node, a, b, work)?,
            NodeView::Threshold(row) => {
                self.threshold_guard(index, theory, node, row.bound, frozen, work)?
            }
        })
    }

    /// The same downward implication rules serve a node's own event and a
    /// known parent's response to an operand. Neither adds a charged visit.
    fn teach_implication<Q: Quota + ?Sized>(
        &mut self,
        node: usize,
        a: usize,
        b: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        if self.known.sure.contains(node) {
            return if self.known.sure.contains(a) {
                self.node_from_pair(b, true, (node, true), (a, true), work)
            } else if self.known.never.contains(b) {
                self.node_from_pair(a, false, (node, true), (b, false), work)
            } else {
                Ok(Step::Unchanged)
            };
        }
        if self.known.never.contains(node) {
            let step = self.node_from_node(a, true, node, false, work)?;
            if step == Step::Contradiction {
                return Ok(step);
            }
            return Ok(step.join(self.node_from_node(b, false, node, false, work)?));
        }
        Ok(Step::Unchanged)
    }

    /// What a chain's own knowledge leaves its operands. A complete processed
    /// count means every operand already has the required bit, so its downward
    /// scan teaches nothing. Counts never lead bits; the root's own event,
    /// parents and support wakeups still run even when this scan is omitted.
    /// A contradictory operand ends the scan: the region is already refuted,
    /// and neither the remaining operands nor their work permits are needed.
    fn teach_chain<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let source = &index.chains[chain];
        let (disjunction, root) = (source.disjunction, source.root);
        let operands = source.leaves(&index.extrema);
        let total = operands.len();
        let mut step = Step::Unchanged;
        // Each branch reads the count only once the root's own bit selects
        // it: a replay's first touch is charged where an eager count is read.
        if self.known.sure.contains(root) {
            let neutral = self
                .known
                .neutral_operands
                .read(&mut self.hooks, chain, work)?;
            if disjunction {
                if neutral + 1 == total {
                    step = step.join(self.unit(index, chain, work)?);
                }
            } else if neutral != total {
                for &operand in operands {
                    self.hooks.visit(work)?;
                    step = step.join(self.node_from_node(operand, true, root, true, work)?);
                    if step == Step::Contradiction {
                        return Ok(step);
                    }
                }
            }
        } else if self.known.never.contains(root) {
            let neutral = self
                .known
                .neutral_operands
                .read(&mut self.hooks, chain, work)?;
            if disjunction {
                if neutral != total {
                    for &operand in operands {
                        self.hooks.visit(work)?;
                        step = step.join(self.node_from_node(operand, false, root, false, work)?);
                        if step == Step::Contradiction {
                            return Ok(step);
                        }
                    }
                }
            } else if neutral + 1 == total {
                step = step.join(self.unit(index, chain, work)?);
            }
        }
        Ok(step)
    }

    /// An operand event already establishes that operand's truth. An
    /// antecedent known false or consequent known true satisfies the parent.
    /// Otherwise its truth is that of the other operand (antecedent true),
    /// or its negation (consequent false). Learn upward first; if the other
    /// operand is open, the parent's knowledge teaches it. A newly learned
    /// parent still has its own queued event and wakeups.
    fn revisit_implication<Q: Quota + ?Sized>(
        &mut self,
        nodes: FormulaView<'_>,
        node: usize,
        changed: usize,
        value: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let NodeView::Implies(a, b) = nodes.node(node).expect("admitted node") else {
            unreachable!("a non-chain parent is an implication");
        };
        debug_assert!(changed == a || changed == b);
        debug_assert!(if value {
            self.known.sure.contains(changed)
        } else {
            self.known.never.contains(changed)
        });
        if (changed == a && !value) || (changed == b && value) {
            return self.node_from_node(node, true, changed, value, work);
        }
        let other = if changed == a { b } else { a };
        let satisfied = if value {
            self.known.sure.contains(other)
        } else {
            self.known.never.contains(other)
        };
        if satisfied {
            // For a=true it is b=true; for b=false it is a=false.
            return self.node_from_node(node, true, other, value, work);
        }
        let refuted = if value {
            self.known.never.contains(other)
        } else {
            self.known.sure.contains(other)
        };
        if refuted {
            return self.node_from_pair(node, false, (changed, value), (other, !value), work);
        }
        if self.known.sure.contains(node) {
            self.node_from_pair(other, value, (node, true), (changed, value), work)
        } else if self.known.never.contains(node) {
            self.node_from_node(other, !value, node, false, work)
        } else {
            Ok(Step::Unchanged)
        }
    }

    /// An atom none of its producers can support is known to fail, and an
    /// atom known to hold with exactly one producer able to support it
    /// forces that producer's body (`unsupported_cut`,
    /// `sole_support_forces`; with circular producers passed over,
    /// `noncircular_unsupported_cut`, `noncircular_sole_rule_forces` and
    /// `noncircular_sole_choice_forces`). A producer can support its atom
    /// when it is not circular, its body is not known to fail and, unless it
    /// is a choice, no other of its heads is known to hold. An open atom
    /// needs only one possible supporter to remain open; a held atom with
    /// two cannot force a sole body. Stop at those witnesses and charge only
    /// visited producers.
    /// Inherited positions skip only prefixes already proved unavailable in
    /// this region or an ancestor; zero or sole support still requires complete
    /// coverage. Later body failure, a competing held head or this atom becoming
    /// held queues a recheck, which revalidates its remaining endpoints.
    fn recheck<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        producers: &Producers,
        atom: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        if self.known.atom_never.contains(atom) {
            return Ok(Step::Unchanged);
        }
        let held = self.known.atom_sure.contains(atom);
        let support = self.known.support_progress.check(
            producers,
            atom,
            held,
            &self.known.never,
            &self.known.atom_sure,
            work,
        )?;
        Ok(match support {
            support::Support::Unavailable => {
                self.atom(index, Some(producers), None, atom, false, work)?
            }
            support::Support::Sole(Some(body)) if held => self.sure(body),
            support::Support::Sole(_) | support::Support::Possible => Step::Unchanged,
        })
    }
}
