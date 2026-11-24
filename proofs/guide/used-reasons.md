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

The argument is compositional: establish a complete reason for each fact,
combine those facts by their original-theory implication, derive a contradiction,
and export a row of the certified consequence class. Union and widening of cones
preserve these implications; dropping an unjustified antecedent does not.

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

Packed spans, ordered unions, complete publication, transfer into the existing
ledger, and original-owner checks remain implementation obligations. So do
finite-width arithmetic, allocation capacities, simultaneous owner accounting,
work and cancellation prefixes, refusal, and retry behavior. These sources
contain no assertion that an event-byte limit bounds RSS or that a failed
attempt can discard performed work. Kernel checking and the complete axiom audit
establish the Lean statements; Rust tests and a source correspondence review
establish narrower executable claims, not a mechanically verified refinement.
