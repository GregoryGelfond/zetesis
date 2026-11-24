# Reasons for an original-theory conflict

A classical contradiction can justify a reusable learned row using fewer input
decisions than the refuted region contains. These modules describe the complete
assumption cones needed for that implication. They do not prove that a bounded
implementation finds every contradiction, or that a Used cone is minimum.

[ReasonSoundness](../Zetesis/ReasonSoundness.lean) defines
`RefuterReasons.FactEntailed N core fact`: every interpretation satisfying the
original reading `N` and the signed input literals in `core` satisfies `fact`.
`assumption_reason` starts with one input literal; `root_reason` requires an
explicit original-theory implication. `rule_reason` combines complete antecedent
cones and an entailment law. `opposed_reasons` combines both sides of an actual
contradiction. `used_refutes` and `used_row` connect its complete cone to the
existing learned-row consequence class under the stated class-inclusion premise.
A missing reason is not a proof of an empty cone.

The hook modules retain their semantic premises as named propositions:

- [UsedBooleanReasons](../Zetesis/UsedBooleanReasons.lean) transports reasons
  through implication, conjunction and disjunction. `SameMeaning`,
  `DisjunctionMeaning`, `ConjunctionMeaning` and `LeafInclusion` authenticate
  decoded nodes and complete leaf coverage. Unit rules retain the parent reason
  and every other neutral child; a counter alone is not an antecedent.
- [UsedIntervalReasons](../Zetesis/UsedIntervalReasons.lean) relates guards to
  numeric requirements through `GuardMeaning`, transports bounds through
  `RowIncluded`, and combines the actual lower/upper or branch reasons.
- [UsedThresholdReasons](../Zetesis/UsedThresholdReasons.lean) uses `MaskReasons`
  to justify all decided row conditions. `processed_bounds` permits numeric
  counters to lag current bits only under the explicit conservative inequalities.
  Forcing and residue laws retain both the mask cone and the transported numeric
  requirement; unknown conditions are not silently assigned a value.
- [UsedPossibleSums](../Zetesis/UsedPossibleSums.lean) reuses the existing
  `AggregateAssignment` finite include/exclude coverage law.
  `NonnegativeWeights`, `SelectionDecomposition` and `ExcludedInterval` connect
  complete original-row selection to completed bounded-sum absence. A possible
  independent sum need not be realizable by correlated conditions; absence can
  refute, while a possible hit cannot certify a model.

A replay need not explain every fact it derives. A fact whose complete cone
would be wider than a row, or would rest on an unexplained fact, simply has no
reason, and every cone that needs it has none either; only the contradiction's
own cone must be complete for a row to follow.

The argument is compositional: establish a complete reason for each fact,
combine those facts by their original-theory implication, derive a contradiction,
and export a row of the certified consequence class. Union and widening of cones
preserve these implications; dropping an unjustified antecedent does not.

## What a fresh replay may leave untouched

Each replay starts from the refuted region's abandoned knowledge. Four modules
show which of its state the replay need not reset, and why the cone it extracts
is unchanged. The first three state a one-operation read-dependency premise and
derive, by induction over completed operations, that the replay reaches the same
semantic outcome as one that resets or maintains that state; the fourth is an
invariant of stamps:

- [UsedClassicalProjection](../Zetesis/UsedClassicalProjection.lean) leaves
  producer-support cursors and the region-publication list alone.
  Under `ClassicalFactorization`, `run_same_classical` keeps the classical
  projection, and `complete_core_remains_entailed` keeps the extracted cone
  entailed through `RefuterReasons.contradiction_core`.
- [UsedRankingProjection](../Zetesis/UsedRankingProjection.lean) neither resets
  nor maintains the split ranking. Under `RankingIndependent`,
  `ranking_maintenance_preserves_prefix` and `completed_replay_preserves_result`
  keep every completed prefix and its result.
- [UsedNeutralInitialization](../Zetesis/UsedNeutralInitialization.lean) replaces
  the neutral-counter clear by first-touch initialization. `Represents` relates
  cells and tags to the eager counts; under `AccessComplete`,
  `first_touch_replay_agrees` gives the eager reset's outcome whatever the
  abandoned cells hold. A count stays acceleration state, never an antecedent.
- [GenerationMarks](../Zetesis/GenerationMarks.lean) keeps witness traversal
  stamps across the reset: advancing the generation makes them stale, and an
  interrupted wrap clear is no fresh epoch.

[UsedReplayEligibility](../Zetesis/UsedReplayEligibility.lean) says when no
replay is needed at all. A narrowing that reached its classical fixed point
without contradiction holds a closed, consistent region inside the refuted one;
the replay's joint fixed point lies above it (`Algebra.joint_least`), so
`replay_consistent` keeps the replay consistent and a capture may skip it.

None of these equates bounded outcomes. Removed operations had admitted costs,
so the same allowance can now reach a later prefix
(`same_budget_need_not_preserve_completion`), and an interrupted reset supplies
no fresh state (`partial_clear_exposes_stale`). Fuel counts completed
operations, not Meter visits.

## Where the log keeps its cones

[UsedSpanPages](../Zetesis/UsedSpanPages.lean) concerns the storage, not the
entailment. Its dense reading gives each fact an optional cone; the log keeps it
as pages of spans in the same append-only arena as the cones, with a directory
naming each run of facts' page once one of them publishes. `Represents` relates
the two readings under `Layout`: named pages lie in the arena and do not
overlap, and every published cone lies in the arena clear of every page.
Appending words, a zeroed page the directory does not yet name included,
changes no reason (`append_preserves`); taking a zeroed page and naming it
changes no lookup, its facts staying missing (`take_page_lookup`,
`take_page_preserves`). A completed publication changes the reading at its
fact alone (`publish_represents`), and a refused one, truncated back to its
starting length with the directory unchanged, changes nothing
(`interrupted_preserves`). A zero span word is a missing reason; an axiom's
span names an empty cone (`zero_span_missing`, `empty_cone_published`).
Forgetting a fact zeroes its span and makes exactly that reason missing
(`forget_represents`): a numeric requirement whose tighter bound cannot be
explained must not keep the cone of its older, weaker bound. A forgotten slot
then reads as never published, so the replay must not republish it as an
axiom; in Rust a requirement fact is published without replacement only by its
row's seeding axiom, which precedes every event.

## Correspondence to the implementation

Rust's original-theory replay supplies signed input-region assumptions and
original roots. It excludes producer support, learned rows, objective bounds,
candidate restrictions and frozen-reduct premises. The exact owner and class
must be authenticated separately. A fresh unlogged contradiction precedes reason
storage, and a fresh logged replay supplies the complete cone; failure to build
one loses optional capture, not the ordinary refutation already established.

The mathematical laws do not authenticate Rust node/atom identities, masks,
grouped row coefficients, prefix/connective recognition, capacity aliases,
queued-event lag, extrema inclusion, or bitset dynamic programming. Each hook
must establish the relevant named premises from those representations. Mutable
requirement reasons must be copied or otherwise preserved so replacement cannot
change an earlier fact's justification. Missing or incomplete coverage cannot
be used as an axiom.

The replay premises are Rust obligations too. `ClassicalFactorization` needs
every support recheck to be queued only when producers are known, and the
verdict-only replay to differ from a publishing one only in omitting the
publication push and its capacity check. `RankingIndependent` needs
split selection to be the ranking's only reader and both ranking traversals of
a node revisit to be skipped together; skipping the reset alone could underflow
a checked decrement. `AccessComplete` needs every neutral-counter access of the
bounded closure to pass through the first-touch adapter; Rust makes that hold by
construction, since a narrowing holds the counts only as `NeutralCounts` typed
by its own mode, whose reads and updates take that mode's hooks. Every chain
identifier must still index both its counter cell and one tag bit. Generation
freshness needs every stamp reader to follow a traversal start or a complete
cone marking. The replay skip needs the narrowing to record the moment it first
enters learned-row matching or the possible-foundedness pass, which run only
after the node, threshold, witness and residual queues are empty, so that the
knowledge is then closed under the classical subjects as they run
(`Algebra.Closed`). Those subjects must be monotone, the bounded possible-sum
check included, on two grounds: a witness at some knowledge persists at any
less precise knowledge, and a refutation needs no more visits as knowledge
grows while a replay pays every visit the narrowing pays at equal knowledge.
So a check the narrowing declined for want of visits cannot refute in the
replay. A defensive decline for an over-allocating allocator falls outside the
second ground; after one, the skip can only forgo a capture. The skip also
needs a replay's contradiction to be an inconsistent joint fixed point.

`PackedReasons` must establish `UsedSpanPages`' premises from its own
representation: `u32` words and their conversions, pages of 64 spans, the
directory's offset-plus-one encoding, the capacity check that precedes every
write of a publication, and the order of the final writes, the span and then a
new page's directory entry, after its last admitted visit. The Lean arena is
unbounded; capacity and refusal are Rust's.

Ordered unions, complete publication, transfer into the existing ledger, and
original-owner checks remain implementation obligations. So do
finite-width arithmetic, allocation capacities, simultaneous owner accounting,
work and cancellation prefixes, refusal, and retry behavior. These sources
contain no assertion that an event-byte limit bounds RSS or that a failed
attempt can discard performed work. Kernel checking and the complete axiom audit
establish the Lean statements; Rust tests and a source correspondence review
establish narrower executable claims, not a mechanically verified refinement.
